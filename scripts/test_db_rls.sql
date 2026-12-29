-- ==============================================================================
-- scripts/test_db_rls.sql
-- Automated PostgreSQL Row Level Security & Allowlisted View Verification
-- Verifies tenant isolation, anon safety, consent gating, and conditional pricing.
-- ==============================================================================

\set ON_ERROR_STOP on

-- Create non-superuser test role so RLS is actually enforced (superusers bypass RLS!)
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'pc_rls_tester') THEN
        CREATE ROLE pc_rls_tester NOINHERIT LOGIN PASSWORD 'test_rls_local_only';
    END IF;
END $$;

GRANT USAGE ON SCHEMA public TO pc_rls_tester;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO pc_rls_tester;
GRANT SELECT ON v_public_pharmacies, v_public_drug_licenses, v_public_pharmacists, v_public_inventory, v_public_hospital_prices TO pc_rls_tester;

-- 1. Check ANON sees ZERO rows from private tables
BEGIN;
SET LOCAL ROLE pc_rls_tester;
SET LOCAL app.current_user_id = '';

DO $$
DECLARE
    c_lic INT;
    c_con INT;
    c_aud INT;
    c_inv INT;
    c_pub INT;
    c_unpub INT;
    c_ret_price INT;
    c_hosp_price INT;
BEGIN
    SELECT COUNT(*) INTO c_lic FROM drug_licenses;
    SELECT COUNT(*) INTO c_con FROM pharmacist_consents;
    SELECT COUNT(*) INTO c_aud FROM audit_logs;
    SELECT COUNT(*) INTO c_inv FROM pharmacy_inventory;
    SELECT COUNT(*) INTO c_pub FROM v_public_pharmacies;
    SELECT COUNT(*) INTO c_unpub FROM v_public_pharmacies WHERE website_slug = 'kashi-wellness-varanasi';
    SELECT COUNT(*) INTO c_ret_price FROM v_public_hospital_prices WHERE pharmacy_id = '20000000-0000-4000-8000-000000000001';
    SELECT COUNT(*) INTO c_hosp_price FROM v_public_hospital_prices WHERE pharmacy_id = '20000000-0000-4000-8000-000000000002';

    IF c_lic <> 0 THEN RAISE EXCEPTION 'RLS FAIL: anon read % drug_licenses', c_lic; END IF;
    IF c_con <> 0 THEN RAISE EXCEPTION 'RLS FAIL: anon read % pharmacist_consents', c_con; END IF;
    IF c_aud <> 0 THEN RAISE EXCEPTION 'RLS FAIL: anon read % audit_logs', c_aud; END IF;
    IF c_inv <> 0 THEN RAISE EXCEPTION 'RLS FAIL: anon read % pharmacy_inventory', c_inv; END IF;
    IF c_unpub <> 0 THEN RAISE EXCEPTION 'RLS FAIL: unpublished tenant leaked in v_public_pharmacies!'; END IF;
    IF c_pub <> 2 THEN RAISE EXCEPTION 'RLS FAIL: expected 2 published pharmacies, got %', c_pub; END IF;
    IF c_ret_price <> 0 THEN RAISE EXCEPTION 'POLICY FAIL: standalone retail leaked % PTR/PTC rows', c_ret_price; END IF;
    IF c_hosp_price < 1 THEN RAISE EXCEPTION 'POLICY FAIL: expected hospital PTR/PTC rows, got %', c_hosp_price; END IF;

    RAISE NOTICE 'PASS [1]: Anonymous isolation & allowlisted public views OK (pub=%, hosp_prices=%)', c_pub, c_hosp_price;
END $$;
COMMIT;

-- 2. Check Tenant Owner A (Gomti Medical) CANNOT see Tenant B (Awadh Hospital) private data
BEGIN;
SET LOCAL ROLE pc_rls_tester;
SET LOCAL app.current_user_id = '00000000-0000-4000-8000-000000000011';

DO $$
DECLARE
    own_lic INT;
    other_lic INT;
    other_prices INT;
    own_aud INT;
BEGIN
    SELECT COUNT(*) INTO own_lic FROM drug_licenses WHERE pharmacy_id = '20000000-0000-4000-8000-000000000001';
    SELECT COUNT(*) INTO other_lic FROM drug_licenses WHERE pharmacy_id = '20000000-0000-4000-8000-000000000002';
    SELECT COUNT(*) INTO other_prices FROM hospital_medicine_prices WHERE pharmacy_id = '20000000-0000-4000-8000-000000000002';
    SELECT COUNT(*) INTO own_aud FROM audit_logs;

    IF own_lic <> 2 THEN RAISE EXCEPTION 'RLS FAIL: owner A should see 2 own licences, saw %', own_lic; END IF;
    IF other_lic <> 0 THEN RAISE EXCEPTION 'RLS FAIL: owner A leaked % tenant B licences!', other_lic; END IF;
    IF other_prices <> 0 THEN RAISE EXCEPTION 'RLS FAIL: owner A leaked % tenant B pricing invoices!', other_prices; END IF;
    IF own_aud <> 0 THEN RAISE EXCEPTION 'RLS FAIL: owner A should not read audit_logs, saw %', own_aud; END IF;

    RAISE NOTICE 'PASS [2]: Cross-tenant isolation for Owner A verified (own_lic=%, other_lic=0, other_prices=0)', own_lic;
END $$;
COMMIT;

-- 3. Check Super Admin CAN read audit logs and all tenants
BEGIN;
SET LOCAL ROLE pc_rls_tester;
SET LOCAL app.current_user_id = '00000000-0000-4000-8000-000000000001';

DO $$
DECLARE
    all_lic INT;
    aud_cnt INT;
BEGIN
    SELECT COUNT(*) INTO all_lic FROM drug_licenses;
    SELECT COUNT(*) INTO aud_cnt FROM audit_logs;
    IF all_lic < 4 THEN RAISE EXCEPTION 'RLS FAIL: super admin expected >=4 licences, got %', all_lic; END IF;
    IF aud_cnt < 1 THEN RAISE EXCEPTION 'RLS FAIL: super admin expected >=1 audit log, got %', aud_cnt; END IF;
    RAISE NOTICE 'PASS [3]: Super admin access verified (licences=%, audits=%)', all_lic, aud_cnt;
END $$;
COMMIT;

-- 4. Verify pharmacist photo consent withdrawal hides photo from v_public_pharmacists
UPDATE pharmacists SET public_photo_path = 'public/demo-photo.jpg' WHERE pharmacist_id = '40000000-0000-4000-8000-000000000001';
DO $$
DECLARE
    shown TEXT;
BEGIN
    SELECT consented_public_photo_path INTO shown FROM v_public_pharmacists WHERE pharmacist_id = '40000000-0000-4000-8000-000000000001';
    IF shown IS NOT NULL THEN RAISE EXCEPTION 'CONSENT FAIL: photo displayed without active consent!'; END IF;
    RAISE NOTICE 'PASS [4]: Consent gate blocks photo display when consent_granted=FALSE';
END $$;
UPDATE pharmacists SET public_photo_path = NULL WHERE pharmacist_id = '40000000-0000-4000-8000-000000000001';
