-- ==============================================================================
-- 0002_rls_policies.sql
-- Strict Row Level Security (RLS) policies for tenant isolation by pharmacy_id.
-- Works on both Supabase (auth.jwt claims) AND standalone PostgreSQL/SQLx
-- via session variables (`app.current_user_id`, `app.current_role`).
-- ==============================================================================

-- Helper functions in public schema (safe in both Supabase & vanilla Postgres 16)
CREATE OR REPLACE FUNCTION app_current_user_id()
RETURNS UUID
LANGUAGE sql
STABLE
AS $$
    SELECT COALESCE(
        NULLIF(current_setting('app.current_user_id', true), '')::uuid,
        NULLIF(current_setting('request.jwt.claim.sub', true), '')::uuid
    );
$$;

CREATE OR REPLACE FUNCTION app_is_super_admin()
RETURNS BOOLEAN
LANGUAGE sql
STABLE
SECURITY DEFINER
AS $$
    SELECT EXISTS (
        SELECT 1 FROM user_roles
        WHERE user_id = app_current_user_id()
          AND role_name = 'super_admin'
    );
$$;

CREATE OR REPLACE FUNCTION app_is_support_admin()
RETURNS BOOLEAN
LANGUAGE sql
STABLE
SECURITY DEFINER
AS $$
    SELECT EXISTS (
        SELECT 1 FROM user_roles
        WHERE user_id = app_current_user_id()
          AND role_name IN ('support_admin', 'super_admin')
    );
$$;

CREATE OR REPLACE FUNCTION app_has_pharmacy_access(target_pharmacy_id UUID)
RETURNS BOOLEAN
LANGUAGE sql
STABLE
SECURITY DEFINER
AS $$
    SELECT
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = target_pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
        OR EXISTS (
            SELECT 1 FROM pharmacy_members pm
            WHERE pm.pharmacy_id = target_pharmacy_id
              AND pm.user_id = app_current_user_id()
              AND pm.is_active = TRUE
        )
        OR EXISTS (
            SELECT 1 FROM support_cases sc
            WHERE sc.pharmacy_id = target_pharmacy_id
              AND sc.assigned_admin_id = app_current_user_id()
              AND sc.status IN ('open', 'in_progress', 'escalated')
        );
$$;

-- Enable RLS on all sensitive / tenant-owned tables
ALTER TABLE users ENABLE ROW LEVEL SECURITY;
ALTER TABLE user_roles ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacies ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_members ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_domains ENABLE ROW LEVEL SECURITY;
ALTER TABLE drug_licenses ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacists ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacist_consents ENABLE ROW LEVEL SECURITY;
ALTER TABLE medicines ENABLE ROW LEVEL SECURITY;
ALTER TABLE pharmacy_inventory ENABLE ROW LEVEL SECURITY;
ALTER TABLE stock_import_batches ENABLE ROW LEVEL SECURITY;
ALTER TABLE stock_update_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE stock_snapshots ENABLE ROW LEVEL SECURITY;
ALTER TABLE hospital_medicine_prices ENABLE ROW LEVEL SECURITY;
ALTER TABLE price_history ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_checks ENABLE ROW LEVEL SECURITY;
ALTER TABLE public_websites ENABLE ROW LEVEL SECURITY;
ALTER TABLE qr_codes ENABLE ROW LEVEL SECURITY;
ALTER TABLE review_applications ENABLE ROW LEVEL SECURITY;
ALTER TABLE review_decisions ENABLE ROW LEVEL SECURITY;
ALTER TABLE notifications ENABLE ROW LEVEL SECURITY;
ALTER TABLE support_cases ENABLE ROW LEVEL SECURITY;
ALTER TABLE audit_logs ENABLE ROW LEVEL SECURITY;
ALTER TABLE contact_inquiries ENABLE ROW LEVEL SECURITY;

-- Note: Create non-superuser role for RLS verification tests if desired:
--   CREATE ROLE app_user NOINHERIT LOGIN PASSWORD '...';

-- users: only self or super admin
DROP POLICY IF EXISTS users_self_select ON users;
CREATE POLICY users_self_select ON users
    FOR SELECT USING (user_id = app_current_user_id() OR app_is_super_admin());

DROP POLICY IF EXISTS users_self_update ON users;
CREATE POLICY users_self_update ON users
    FOR UPDATE USING (user_id = app_current_user_id() OR app_is_super_admin());

-- user_roles: self read or super admin manage
DROP POLICY IF EXISTS user_roles_select ON user_roles;
CREATE POLICY user_roles_select ON user_roles
    FOR SELECT USING (user_id = app_current_user_id() OR app_is_super_admin());

DROP POLICY IF EXISTS user_roles_admin_all ON user_roles;
CREATE POLICY user_roles_admin_all ON user_roles
    FOR ALL USING (app_is_super_admin()) WITH CHECK (app_is_super_admin());

-- pharmacies: owner/member/assigned support/super admin can read; published visible through explicit public views only
DROP POLICY IF EXISTS pharmacies_tenant_select ON pharmacies;
CREATE POLICY pharmacies_tenant_select ON pharmacies
    FOR SELECT USING (
        app_has_pharmacy_access(pharmacy_id)
        OR publication_status = 'published'
    );

DROP POLICY IF EXISTS pharmacies_tenant_insert ON pharmacies;
CREATE POLICY pharmacies_tenant_insert ON pharmacies
    FOR INSERT WITH CHECK (
        owner_user_id = app_current_user_id()
        OR app_is_super_admin()
    );

DROP POLICY IF EXISTS pharmacies_tenant_update ON pharmacies;
CREATE POLICY pharmacies_tenant_update ON pharmacies
    FOR UPDATE USING (
        owner_user_id = app_current_user_id()
        OR app_is_super_admin()
    )
    WITH CHECK (
        owner_user_id = app_current_user_id()
        OR app_is_super_admin()
    );

-- pharmacy_members: tenant owner / self / super admin
DROP POLICY IF EXISTS pharmacy_members_select ON pharmacy_members;
CREATE POLICY pharmacy_members_select ON pharmacy_members
    FOR SELECT USING (
        user_id = app_current_user_id()
        OR app_has_pharmacy_access(pharmacy_id)
    );

DROP POLICY IF EXISTS pharmacy_members_manage ON pharmacy_members;
CREATE POLICY pharmacy_members_manage ON pharmacy_members
    FOR ALL USING (
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = pharmacy_members.pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
    )
    WITH CHECK (
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = pharmacy_members.pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
    );

-- tenant_domains: public can read active verified mappings ONLY; tenant/admin manages
DROP POLICY IF EXISTS tenant_domains_select ON tenant_domains;
CREATE POLICY tenant_domains_select ON tenant_domains
    FOR SELECT USING (
        (domain_status = 'active' AND verification_status = 'verified')
        OR app_has_pharmacy_access(pharmacy_id)
    );

DROP POLICY IF EXISTS tenant_domains_manage ON tenant_domains;
CREATE POLICY tenant_domains_manage ON tenant_domains
    FOR ALL USING (app_is_super_admin()) WITH CHECK (app_is_super_admin());

-- drug_licenses: private evidence never exposed to anon; tenant members/admin only
DROP POLICY IF EXISTS drug_licenses_tenant_access ON drug_licenses;
CREATE POLICY drug_licenses_tenant_access ON drug_licenses
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = drug_licenses.pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
    );

-- pharmacists: tenant access only (public data served strictly via allowlisted view/API)
DROP POLICY IF EXISTS pharmacists_tenant_access ON pharmacists;
CREATE POLICY pharmacists_tenant_access ON pharmacists
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = pharmacists.pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
    );

-- pharmacist_consents: strictly private to tenant owner / admin
DROP POLICY IF EXISTS pharmacist_consents_tenant_access ON pharmacist_consents;
CREATE POLICY pharmacist_consents_tenant_access ON pharmacist_consents
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (
        app_is_super_admin()
        OR EXISTS (
            SELECT 1 FROM pharmacies p
            WHERE p.pharmacy_id = pharmacist_consents.pharmacy_id
              AND p.owner_user_id = app_current_user_id()
        )
    );

-- medicines: shared catalogue (pharmacy_id IS NULL) readable by all authenticated; tenant-owned scoped
DROP POLICY IF EXISTS medicines_select ON medicines;
CREATE POLICY medicines_select ON medicines
    FOR SELECT USING (
        pharmacy_id IS NULL
        OR app_has_pharmacy_access(pharmacy_id)
    );

DROP POLICY IF EXISTS medicines_manage ON medicines;
CREATE POLICY medicines_manage ON medicines
    FOR ALL USING (
        app_is_super_admin()
        OR (pharmacy_id IS NOT NULL AND app_has_pharmacy_access(pharmacy_id))
    )
    WITH CHECK (
        app_is_super_admin()
        OR (pharmacy_id IS NOT NULL AND app_has_pharmacy_access(pharmacy_id))
    );

-- pharmacy_inventory: tenant access only (public availability served via allowlisted view/API)
DROP POLICY IF EXISTS inventory_tenant_access ON pharmacy_inventory;
CREATE POLICY inventory_tenant_access ON pharmacy_inventory
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (app_has_pharmacy_access(pharmacy_id));

-- stock_import_batches, logs, snapshots: strictly tenant-isolated
DROP POLICY IF EXISTS stock_imports_tenant_access ON stock_import_batches;
CREATE POLICY stock_imports_tenant_access ON stock_import_batches
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS stock_logs_tenant_access ON stock_update_logs;
CREATE POLICY stock_logs_tenant_access ON stock_update_logs
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS stock_snapshots_tenant_access ON stock_snapshots;
CREATE POLICY stock_snapshots_tenant_access ON stock_snapshots
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

-- hospital_medicine_prices & price_history: tenant isolated (private invoices never public)
DROP POLICY IF EXISTS hospital_prices_tenant_access ON hospital_medicine_prices;
CREATE POLICY hospital_prices_tenant_access ON hospital_medicine_prices
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS price_history_tenant_access ON price_history;
CREATE POLICY price_history_tenant_access ON price_history
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

-- compliance_checks
DROP POLICY IF EXISTS compliance_checks_tenant_access ON compliance_checks;
CREATE POLICY compliance_checks_tenant_access ON compliance_checks
    FOR ALL USING (app_has_pharmacy_access(pharmacy_id))
    WITH CHECK (app_is_super_admin() OR app_has_pharmacy_access(pharmacy_id));

-- public_websites & qr_codes
DROP POLICY IF EXISTS public_websites_select ON public_websites;
CREATE POLICY public_websites_select ON public_websites
    FOR SELECT USING (is_published = TRUE OR app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS public_websites_manage ON public_websites;
CREATE POLICY public_websites_manage ON public_websites
    FOR ALL USING (app_is_super_admin()) WITH CHECK (app_is_super_admin());

DROP POLICY IF EXISTS qr_codes_select ON qr_codes;
CREATE POLICY qr_codes_select ON qr_codes
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS qr_codes_manage ON qr_codes;
CREATE POLICY qr_codes_manage ON qr_codes
    FOR ALL USING (app_is_super_admin()) WITH CHECK (app_is_super_admin());

-- review_applications & decisions
DROP POLICY IF EXISTS review_apps_select ON review_applications;
CREATE POLICY review_apps_select ON review_applications
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS review_apps_insert ON review_applications;
CREATE POLICY review_apps_insert ON review_applications
    FOR INSERT WITH CHECK (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS review_apps_admin_update ON review_applications;
CREATE POLICY review_apps_admin_update ON review_applications
    FOR UPDATE USING (app_is_super_admin()) WITH CHECK (app_is_super_admin());

DROP POLICY IF EXISTS review_decisions_select ON review_decisions;
CREATE POLICY review_decisions_select ON review_decisions
    FOR SELECT USING (app_has_pharmacy_access(pharmacy_id));

DROP POLICY IF EXISTS review_decisions_insert ON review_decisions;
CREATE POLICY review_decisions_insert ON review_decisions
    FOR INSERT WITH CHECK (app_is_super_admin());

-- notifications: strictly recipient or super admin
DROP POLICY IF EXISTS notifications_recipient ON notifications;
CREATE POLICY notifications_recipient ON notifications
    FOR SELECT USING (recipient_user_id = app_current_user_id() OR app_is_super_admin());

DROP POLICY IF EXISTS notifications_update ON notifications;
CREATE POLICY notifications_update ON notifications
    FOR UPDATE USING (recipient_user_id = app_current_user_id() OR app_is_super_admin());

-- support_cases: creator, assigned support admin, or super admin
DROP POLICY IF EXISTS support_cases_access ON support_cases;
CREATE POLICY support_cases_access ON support_cases
    FOR SELECT USING (
        created_by = app_current_user_id()
        OR assigned_admin_id = app_current_user_id()
        OR app_is_super_admin()
    );

DROP POLICY IF EXISTS support_cases_insert ON support_cases;
CREATE POLICY support_cases_insert ON support_cases
    FOR INSERT WITH CHECK (created_by = app_current_user_id());

DROP POLICY IF EXISTS support_cases_update ON support_cases;
CREATE POLICY support_cases_update ON support_cases
    FOR UPDATE USING (assigned_admin_id = app_current_user_id() OR app_is_super_admin());

-- audit_logs: strictly super admin read-only (no public/owner tampering)
DROP POLICY IF EXISTS audit_logs_super_admin_read ON audit_logs;
CREATE POLICY audit_logs_super_admin_read ON audit_logs
    FOR SELECT USING (app_is_super_admin());

-- contact_inquiries: super admin only read; public submit through API
DROP POLICY IF EXISTS contact_inquiries_admin ON contact_inquiries;
CREATE POLICY contact_inquiries_admin ON contact_inquiries
    FOR SELECT USING (app_is_super_admin());

-- ------------------------------------------------------------------------------
-- Explicit ALLOWLISTED Public Views (safe projections — ZERO private fields)
-- ------------------------------------------------------------------------------

CREATE OR REPLACE VIEW v_public_pharmacies AS
SELECT
    p.pharmacy_id,
    p.website_slug,
    p.registered_firm_name,
    p.public_display_name,
    p.pharmacy_category,
    p.custom_category_label,
    p.licence_holder_name,
    p.licensed_premises_address,
    p.city_town,
    p.district,
    p.state,
    p.pincode,
    p.public_phone,
    p.public_email,
    p.opening_hours_note,
    p.opening_hours_note_hi,
    p.holiday_note,
    p.holiday_note_hi,
    p.latitude,
    p.longitude,
    p.logo_media_path,
    p.shop_photo_media_path,
    p.pricing_disclosure_enabled,
    p.last_stock_published_at,
    p.published_at
FROM pharmacies p
WHERE p.publication_status = 'published';

CREATE OR REPLACE VIEW v_public_drug_licenses AS
SELECT
    dl.licence_id,
    dl.pharmacy_id,
    dl.licence_form_type,
    dl.licence_number,
    dl.licence_holder_name,
    dl.issuing_authority,
    dl.issue_date,
    dl.validity_type,
    dl.valid_until,
    dl.renewal_status,
    dl.verification_status
FROM drug_licenses dl
JOIN pharmacies p ON p.pharmacy_id = dl.pharmacy_id
WHERE p.publication_status = 'published'
  AND dl.public_visible = TRUE
  AND dl.verification_status = 'platform_reviewed';

CREATE OR REPLACE VIEW v_public_pharmacists AS
SELECT
    ph.pharmacist_id,
    ph.pharmacy_id,
    ph.full_name,
    ph.qualification,
    ph.state_pharmacy_council,
    ph.registration_number,
    ph.shift_note,
    -- STRICT CONSENT GATE: public_photo_path returned ONLY if latest consent record is granted & not withdrawn
    CASE
        WHEN latest_c.consent_granted = TRUE AND latest_c.withdrawn_at IS NULL
            THEN ph.public_photo_path
        ELSE NULL
    END AS consented_public_photo_path
FROM pharmacists ph
JOIN pharmacies p ON p.pharmacy_id = ph.pharmacy_id
LEFT JOIN LATERAL (
    SELECT pc.consent_granted, pc.withdrawn_at
    FROM pharmacist_consents pc
    WHERE pc.pharmacist_id = ph.pharmacist_id
      AND pc.consent_type = 'public_photo_display'
    ORDER BY pc.created_at DESC
    LIMIT 1
) latest_c ON TRUE
WHERE p.publication_status = 'published'
  AND ph.is_active = TRUE
  AND ph.publication_status = 'published';

CREATE OR REPLACE VIEW v_public_inventory AS
SELECT
    pi.inventory_id,
    pi.pharmacy_id,
    m.medicine_name,
    m.brand_name,
    m.generic_name,
    m.composition,
    m.strength,
    m.dosage_form,
    m.pack_size,
    m.manufacturer,
    pi.availability_status,
    CASE WHEN pi.show_mrp_publicly THEN pi.mrp_amount ELSE NULL END AS mrp_amount,
    pi.published_at
FROM pharmacy_inventory pi
JOIN pharmacies p ON p.pharmacy_id = pi.pharmacy_id
JOIN medicines m ON m.medicine_id = pi.medicine_id
WHERE p.publication_status = 'published'
  AND pi.public_visible = TRUE
  AND pi.availability_status <> 'not_published';

CREATE OR REPLACE VIEW v_public_hospital_prices AS
SELECT
    hp.price_id,
    hp.pharmacy_id,
    hp.manufacturer,
    hp.brand_name,
    hp.generic_composition,
    hp.strength,
    hp.pack_size,
    hp.ptr_amount,
    hp.ptc_amount,
    hp.mrp_amount,
    hp.effective_date,
    hp.last_updated_at
FROM hospital_medicine_prices hp
JOIN pharmacies p ON p.pharmacy_id = hp.pharmacy_id
WHERE p.publication_status = 'published'
  AND p.pricing_disclosure_enabled = TRUE
  AND hp.public_visible = TRUE;
