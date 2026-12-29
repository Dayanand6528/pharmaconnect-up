-- ==============================================================================
-- 0001_initial_schema.sql
-- Multi-Tenant Pharmacy Transparency Platform (Uttar Pradesh, India)
-- PostgreSQL 15+/16+ & Supabase compatible schema
-- All timestamps stored in UTC (TIMESTAMPTZ). Display formatted in Asia/Kolkata.
-- NO patient health data, NO prescriptions, NO ordering/cart/payment tables.
-- ==============================================================================

CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- ------------------------------------------------------------------------------
-- Enums / Domain-checked text types (using CHECK constraints for easy evolution)
-- ------------------------------------------------------------------------------

-- 1. Users (mirrors auth provider identity; never stores raw passwords in prod)
CREATE TABLE IF NOT EXISTS users (
    user_id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT,
    full_name       TEXT NOT NULL,
    password_hash   TEXT, -- Optional: used only in local dev auth mode when Supabase Auth is disabled
    email_verified  BOOLEAN NOT NULL DEFAULT FALSE,
    phone_verified  BOOLEAN NOT NULL DEFAULT FALSE,
    preferred_lang  TEXT NOT NULL DEFAULT 'en' CHECK (preferred_lang IN ('en', 'hi')),
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    terms_accepted_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 2. Platform-level user roles
CREATE TABLE IF NOT EXISTS user_roles (
    role_id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id         UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    role_name       TEXT NOT NULL CHECK (role_name IN (
                        'super_admin',
                        'support_admin',
                        'pharmacy_owner',
                        'pharmacy_staff'
                    )),
    assigned_by     UUID REFERENCES users(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, role_name)
);
CREATE INDEX IF NOT EXISTS idx_user_roles_user ON user_roles(user_id);

-- 3. Platform settings (configurable defaults, no hardcoded regulatory claims)
CREATE TABLE IF NOT EXISTS platform_settings (
    setting_key     TEXT PRIMARY KEY,
    setting_value   JSONB NOT NULL,
    description     TEXT,
    updated_by      UUID REFERENCES users(user_id),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4. Admin-configurable reserved slugs
CREATE TABLE IF NOT EXISTS reserved_slugs (
    slug            TEXT PRIMARY KEY,
    reason          TEXT NOT NULL DEFAULT 'Reserved platform hostname',
    created_by      UUID REFERENCES users(user_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. Pharmacies (primary tenant entity)
CREATE TABLE IF NOT EXISTS pharmacies (
    pharmacy_id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_user_id               UUID NOT NULL REFERENCES users(user_id),
    registered_firm_name        TEXT NOT NULL,
    public_display_name         TEXT NOT NULL,
    pharmacy_category           TEXT NOT NULL CHECK (pharmacy_category IN (
                                    'standalone_retail',
                                    'hospital_inpatient',
                                    'nursing_home',
                                    'clinic_dispensary',
                                    'custom'
                                )),
    custom_category_label       TEXT,
    ownership_type              TEXT NOT NULL DEFAULT 'proprietorship' CHECK (ownership_type IN (
                                    'proprietorship',
                                    'partnership',
                                    'private_limited',
                                    'llp',
                                    'trust_hospital',
                                    'society',
                                    'government_hospital',
                                    'other'
                                )),
    licence_holder_name         TEXT NOT NULL,
    licensed_premises_address   TEXT NOT NULL,
    address_line_1              TEXT,
    address_line_2              TEXT,
    landmark                    TEXT,
    city_town                   TEXT,
    district                    TEXT NOT NULL,
    state                       TEXT NOT NULL DEFAULT 'Uttar Pradesh',
    pincode                     TEXT NOT NULL CHECK (pincode ~ '^[1-9][0-9]{5}$'),
    public_phone                TEXT,
    public_email                TEXT,
    opening_hours_note          TEXT,
    opening_hours_note_hi       TEXT,
    holiday_note                TEXT,
    holiday_note_hi             TEXT,
    latitude                    NUMERIC(9, 6),
    longitude                   NUMERIC(9, 6),
    logo_media_path             TEXT,
    shop_photo_media_path       TEXT,
    website_slug                TEXT UNIQUE,
    publication_status          TEXT NOT NULL DEFAULT 'draft' CHECK (publication_status IN (
                                    'draft',
                                    'submitted',
                                    'correction_requested',
                                    'approved',
                                    'published',
                                    'rejected',
                                    'suspended'
                                )),
    stock_update_interval_days  INTEGER NOT NULL DEFAULT 7 CHECK (stock_update_interval_days >= 1 AND stock_update_interval_days <= 90),
    last_stock_published_at     TIMESTAMPTZ,
    next_stock_due_at           TIMESTAMPTZ,
    pricing_disclosure_enabled  BOOLEAN NOT NULL DEFAULT FALSE,
    owner_declaration_accepted  BOOLEAN NOT NULL DEFAULT FALSE,
    owner_declaration_at        TIMESTAMPTZ,
    active_rule_version_id      UUID,
    suspension_reason           TEXT,
    published_at                TIMESTAMPTZ,
    created_at                  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at                  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_website_slug_format CHECK (
        website_slug IS NULL OR (
            length(website_slug) BETWEEN 3 AND 48
            AND website_slug ~ '^[a-z0-9]([a-z0-9-]*[a-z0-9])?$'
            AND website_slug NOT LIKE '%--%'
        )
    )
);
CREATE INDEX IF NOT EXISTS idx_pharmacies_owner ON pharmacies(owner_user_id);
CREATE INDEX IF NOT EXISTS idx_pharmacies_slug ON pharmacies(website_slug);
CREATE INDEX IF NOT EXISTS idx_pharmacies_pub_status ON pharmacies(publication_status);
CREATE INDEX IF NOT EXISTS idx_pharmacies_district ON pharmacies(district);
CREATE INDEX IF NOT EXISTS idx_pharmacies_category ON pharmacies(pharmacy_category);

-- 6. Pharmacy members (tenant-scoped RBAC for owners and staff)
CREATE TABLE IF NOT EXISTS pharmacy_members (
    member_id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id     UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    user_id         UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    member_role     TEXT NOT NULL CHECK (member_role IN ('owner', 'staff')),
    can_edit_profile    BOOLEAN NOT NULL DEFAULT FALSE,
    can_manage_stock    BOOLEAN NOT NULL DEFAULT TRUE,
    can_import_stock    BOOLEAN NOT NULL DEFAULT TRUE,
    can_manage_pricing  BOOLEAN NOT NULL DEFAULT FALSE,
    can_manage_staff    BOOLEAN NOT NULL DEFAULT FALSE,
    invited_by      UUID REFERENCES users(user_id),
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (pharmacy_id, user_id)
);
CREATE INDEX IF NOT EXISTS idx_pharmacy_members_pharmacy ON pharmacy_members(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_pharmacy_members_user ON pharmacy_members(user_id);

-- 7. Tenant domains (exact custom domains and approved wildcard subdomain mappings)
CREATE TABLE IF NOT EXISTS tenant_domains (
    domain_id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    hostname            TEXT NOT NULL UNIQUE,
    domain_type         TEXT NOT NULL CHECK (domain_type IN ('subdomain', 'custom')),
    slug                TEXT,
    verification_token  TEXT,
    verification_status TEXT NOT NULL DEFAULT 'pending' CHECK (verification_status IN ('pending', 'verified', 'failed', 'revoked')),
    domain_status       TEXT NOT NULL DEFAULT 'inactive' CHECK (domain_status IN ('inactive', 'active', 'suspended', 'retired')),
    is_primary          BOOLEAN NOT NULL DEFAULT FALSE,
    verified_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_hostname_lowercase CHECK (hostname = lower(hostname))
);
CREATE INDEX IF NOT EXISTS idx_tenant_domains_pharmacy ON tenant_domains(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_tenant_domains_lookup ON tenant_domains(hostname, domain_status, verification_status);

-- 8. Drug licences (multiple per pharmacy; private evidence separated from public fields)
CREATE TABLE IF NOT EXISTS drug_licenses (
    licence_id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id             UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    licence_form_type       TEXT NOT NULL, -- e.g., Form 20, Form 21, Form 20B, Form 21B, Wholesale/Retail/Hospital
    licence_number          TEXT NOT NULL,
    licence_holder_name     TEXT NOT NULL,
    issuing_authority       TEXT NOT NULL DEFAULT 'UP FSDA / State Licensing Authority',
    issue_date              DATE,
    validity_type           TEXT NOT NULL DEFAULT 'date_bound' CHECK (validity_type IN (
                                'date_bound',
                                'perpetual_retention',
                                'renewal_pending',
                                'unknown_verify'
                            )),
    valid_until             DATE,
    retention_fee_due_date  DATE,
    renewal_status          TEXT NOT NULL DEFAULT 'active' CHECK (renewal_status IN (
                                'active',
                                'retention_due',
                                'renewal_submitted',
                                'expired',
                                'cancelled',
                                'under_review'
                            )),
    private_evidence_path   TEXT, -- Private storage key; NEVER returned publicly
    private_evidence_name   TEXT,
    public_visible          BOOLEAN NOT NULL DEFAULT TRUE,
    verification_status     TEXT NOT NULL DEFAULT 'pending' CHECK (verification_status IN (
                                'pending',
                                'platform_reviewed',
                                'correction_requested',
                                'rejected'
                            )),
    reviewed_by             UUID REFERENCES users(user_id),
    reviewed_at             TIMESTAMPTZ,
    private_notes           TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_drug_licenses_pharmacy ON drug_licenses(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_drug_licenses_number ON drug_licenses(licence_number);

-- 9. Pharmacists (multiple per pharmacy; photo consent strictly enforced)
CREATE TABLE IF NOT EXISTS pharmacists (
    pharmacist_id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id             UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    full_name               TEXT NOT NULL,
    qualification           TEXT,
    state_pharmacy_council  TEXT NOT NULL DEFAULT 'Uttar Pradesh State Pharmacy Council',
    registration_number     TEXT NOT NULL,
    appointment_note        TEXT,
    shift_note              TEXT,
    private_cert_path       TEXT, -- Private storage key
    private_orig_photo_path TEXT, -- Private original photo; NEVER public
    public_photo_path       TEXT, -- Published derivative only when consent is active
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    verification_status     TEXT NOT NULL DEFAULT 'pending' CHECK (verification_status IN (
                                'pending',
                                'platform_reviewed',
                                'correction_requested',
                                'rejected'
                            )),
    publication_status      TEXT NOT NULL DEFAULT 'draft' CHECK (publication_status IN ('draft', 'published', 'hidden')),
    reviewed_by             UUID REFERENCES users(user_id),
    reviewed_at             TIMESTAMPTZ,
    private_notes           TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_pharmacists_pharmacy ON pharmacists(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_pharmacists_reg_no ON pharmacists(registration_number);

-- 10. Pharmacist photo consent ledger (append/versioned; withdrawal removes public photo)
CREATE TABLE IF NOT EXISTS pharmacist_consents (
    consent_id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id             UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    pharmacist_id           UUID NOT NULL REFERENCES pharmacists(pharmacist_id) ON DELETE CASCADE,
    consent_type            TEXT NOT NULL DEFAULT 'public_photo_display' CHECK (consent_type IN ('public_photo_display')),
    consent_granted         BOOLEAN NOT NULL,
    consent_text_version    TEXT NOT NULL,
    consent_text_snapshot   TEXT NOT NULL,
    evidence_file_path      TEXT, -- Private storage key
    recorded_by             UUID REFERENCES users(user_id),
    consented_at            TIMESTAMPTZ,
    withdrawn_at            TIMESTAMPTZ,
    withdrawal_reason       TEXT,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_pharmacist_consents_pharmacist ON pharmacist_consents(pharmacist_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_pharmacist_consents_pharmacy ON pharmacist_consents(pharmacy_id);

-- 11. Medicine catalogue (shared reference + pharmacy-scoped additions allowed)
CREATE TABLE IF NOT EXISTS medicines (
    medicine_id     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id     UUID REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE, -- NULL = shared catalogue item
    medicine_name   TEXT NOT NULL,
    brand_name      TEXT,
    generic_name    TEXT,
    composition     TEXT,
    strength        TEXT,
    dosage_form     TEXT,
    pack_size       TEXT,
    manufacturer    TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_medicines_name ON medicines(lower(medicine_name));
CREATE INDEX IF NOT EXISTS idx_medicines_generic ON medicines(lower(COALESCE(generic_name, '')));
CREATE INDEX IF NOT EXISTS idx_medicines_pharmacy ON medicines(pharmacy_id);

-- 12. Pharmacy inventory (private quantities/batch/expiry separated from public availability)
CREATE TABLE IF NOT EXISTS pharmacy_inventory (
    inventory_id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id             UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    medicine_id             UUID NOT NULL REFERENCES medicines(medicine_id) ON DELETE RESTRICT,
    availability_status     TEXT NOT NULL DEFAULT 'not_published' CHECK (availability_status IN (
                                'in_stock',
                                'out_of_stock',
                                'temporarily_unavailable',
                                'not_published'
                            )),
    public_visible          BOOLEAN NOT NULL DEFAULT TRUE,
    show_mrp_publicly       BOOLEAN NOT NULL DEFAULT FALSE,
    mrp_amount              NUMERIC(12, 2) CHECK (mrp_amount IS NULL OR mrp_amount >= 0),
    -- Private-by-default operational fields (NEVER exposed on public endpoints)
    private_quantity        INTEGER CHECK (private_quantity IS NULL OR private_quantity >= 0),
    private_batch_number    TEXT,
    private_expiry_date     DATE,
    notes_private           TEXT,
    last_verified_at        TIMESTAMPTZ,
    last_verified_by        UUID REFERENCES users(user_id),
    published_at            TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (pharmacy_id, medicine_id)
);
CREATE INDEX IF NOT EXISTS idx_inventory_pharmacy ON pharmacy_inventory(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_inventory_public ON pharmacy_inventory(pharmacy_id, public_visible, availability_status);

-- 13. Stock import batches (safe staging; failed batches never corrupt published inventory)
CREATE TABLE IF NOT EXISTS stock_import_batches (
    batch_id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    uploaded_by         UUID NOT NULL REFERENCES users(user_id),
    source_filename     TEXT NOT NULL,
    file_format         TEXT NOT NULL CHECK (file_format IN ('csv', 'xlsx')),
    status              TEXT NOT NULL DEFAULT 'validated' CHECK (status IN (
                            'uploaded',
                            'validated',
                            'failed_validation',
                            'published',
                            'cancelled'
                        )),
    total_rows          INTEGER NOT NULL DEFAULT 0,
    valid_rows          INTEGER NOT NULL DEFAULT 0,
    error_rows          INTEGER NOT NULL DEFAULT 0,
    duplicate_rows      INTEGER NOT NULL DEFAULT 0,
    column_mapping      JSONB,
    preview_rows        JSONB,
    error_report        JSONB,
    published_at        TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_stock_imports_pharmacy ON stock_import_batches(pharmacy_id, created_at DESC);

-- 14. Stock update logs (audit history of every publication/draft)
CREATE TABLE IF NOT EXISTS stock_update_logs (
    log_id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    actor_user_id       UUID REFERENCES users(user_id),
    batch_id            UUID REFERENCES stock_import_batches(batch_id),
    action_type         TEXT NOT NULL CHECK (action_type IN (
                            'draft_save',
                            'manual_publish',
                            'import_publish',
                            'import_failed',
                            'availability_edit'
                        )),
    items_affected      INTEGER NOT NULL DEFAULT 0,
    summary_note        TEXT,
    published_at        TIMESTAMPTZ,
    next_due_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_stock_logs_pharmacy ON stock_update_logs(pharmacy_id, created_at DESC);

-- 15. Stock snapshots (immutable point-in-time record of each published stock list)
CREATE TABLE IF NOT EXISTS stock_snapshots (
    snapshot_id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    published_by        UUID REFERENCES users(user_id),
    batch_id            UUID REFERENCES stock_import_batches(batch_id),
    published_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    next_due_at         TIMESTAMPTZ NOT NULL,
    item_count          INTEGER NOT NULL DEFAULT 0,
    in_stock_count      INTEGER NOT NULL DEFAULT 0,
    out_of_stock_count  INTEGER NOT NULL DEFAULT 0,
    snapshot_data       JSONB NOT NULL, -- Public-safe allowlisted snapshot array
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_stock_snapshots_pharmacy ON stock_snapshots(pharmacy_id, published_at DESC);

-- 16. Conditional hospital / in-patient medicine pricing (NEVER fabricate PTR/PTC)
CREATE TABLE IF NOT EXISTS hospital_medicine_prices (
    price_id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id             UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    medicine_id             UUID NOT NULL REFERENCES medicines(medicine_id) ON DELETE RESTRICT,
    manufacturer            TEXT NOT NULL,
    brand_name              TEXT NOT NULL,
    generic_composition     TEXT NOT NULL,
    strength                TEXT,
    pack_size               TEXT,
    ptr_amount              NUMERIC(12, 2) CHECK (ptr_amount IS NULL OR ptr_amount >= 0),
    ptc_amount              NUMERIC(12, 2) CHECK (ptc_amount IS NULL OR ptc_amount >= 0),
    mrp_amount              NUMERIC(12, 2) CHECK (mrp_amount IS NULL OR mrp_amount >= 0),
    effective_date          DATE NOT NULL DEFAULT CURRENT_DATE,
    -- Private procurement metadata; NEVER returned publicly
    private_invoice_ref     TEXT,
    private_invoice_path    TEXT,
    private_supplier_note   TEXT,
    verification_status     TEXT NOT NULL DEFAULT 'pending' CHECK (verification_status IN (
                                'pending',
                                'platform_reviewed',
                                'correction_requested',
                                'rejected'
                            )),
    public_visible          BOOLEAN NOT NULL DEFAULT FALSE,
    updated_by              UUID REFERENCES users(user_id),
    last_updated_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_hospital_prices_pharmacy ON hospital_medicine_prices(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_hospital_prices_public ON hospital_medicine_prices(pharmacy_id, public_visible);

-- 17. Price history (preserves previous PTR/PTC/MRP values)
CREATE TABLE IF NOT EXISTS price_history (
    history_id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    price_id            UUID NOT NULL REFERENCES hospital_medicine_prices(price_id) ON DELETE CASCADE,
    previous_ptr        NUMERIC(12, 2),
    previous_ptc        NUMERIC(12, 2),
    previous_mrp        NUMERIC(12, 2),
    new_ptr             NUMERIC(12, 2),
    new_ptc             NUMERIC(12, 2),
    new_mrp             NUMERIC(12, 2),
    effective_date      DATE NOT NULL,
    changed_by          UUID REFERENCES users(user_id),
    change_reason       TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_price_history_price ON price_history(price_id, created_at DESC);

-- 18. Compliance rules (configurable by category, NOT legal advice)
CREATE TABLE IF NOT EXISTS compliance_rules (
    rule_id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rule_code           TEXT NOT NULL UNIQUE,
    title_en            TEXT NOT NULL,
    title_hi            TEXT NOT NULL,
    description_en      TEXT NOT NULL,
    description_hi      TEXT NOT NULL,
    category_scope      TEXT[] NOT NULL DEFAULT ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary'],
    is_active           BOOLEAN NOT NULL DEFAULT TRUE,
    created_by          UUID REFERENCES users(user_id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 19. Compliance rule versions (versioned effective dates & source confirmation status)
CREATE TABLE IF NOT EXISTS compliance_rule_versions (
    rule_version_id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rule_id                 UUID NOT NULL REFERENCES compliance_rules(rule_id) ON DELETE CASCADE,
    version_number          INTEGER NOT NULL,
    is_required             BOOLEAN NOT NULL DEFAULT TRUE,
    publicly_visible        BOOLEAN NOT NULL DEFAULT TRUE,
    effective_from          DATE NOT NULL,
    effective_to            DATE,
    source_status           TEXT NOT NULL DEFAULT 'unverified_assumption' CHECK (source_status IN (
                                'unverified_assumption',
                                'pending_legal_review',
                                'confirmed_reference'
                            )),
    source_note             TEXT,
    config_json             JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_by              UUID REFERENCES users(user_id),
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (rule_id, version_number)
);
CREATE INDEX IF NOT EXISTS idx_rule_versions_rule ON compliance_rule_versions(rule_id, version_number DESC);

-- 20. Compliance / Platform checklist checks (per tenant & rule version)
CREATE TABLE IF NOT EXISTS compliance_checks (
    check_id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    rule_id             UUID NOT NULL REFERENCES compliance_rules(rule_id) ON DELETE CASCADE,
    rule_version_id     UUID NOT NULL REFERENCES compliance_rule_versions(rule_version_id) ON DELETE RESTRICT,
    applicability       TEXT NOT NULL DEFAULT 'applicable' CHECK (applicability IN ('applicable', 'not_applicable', 'pending_review')),
    status              TEXT NOT NULL DEFAULT 'incomplete' CHECK (status IN (
                            'incomplete',
                            'submitted',
                            'platform_reviewed',
                            'correction_requested',
                            'not_applicable'
                        )),
    evidence_note       TEXT,
    owner_action_note   TEXT,
    last_checked_at     TIMESTAMPTZ,
    reviewed_by         UUID REFERENCES users(user_id),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (pharmacy_id, rule_id)
);
CREATE INDEX IF NOT EXISTS idx_compliance_checks_pharmacy ON compliance_checks(pharmacy_id);

-- 21. Public websites (published snapshot configuration per tenant)
CREATE TABLE IF NOT EXISTS public_websites (
    website_id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL UNIQUE REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    slug                TEXT NOT NULL UNIQUE,
    template_key        TEXT NOT NULL DEFAULT 'healthcare_navy_v1',
    default_lang        TEXT NOT NULL DEFAULT 'en' CHECK (default_lang IN ('en', 'hi')),
    bilingual_enabled   BOOLEAN NOT NULL DEFAULT TRUE,
    show_pricing_table  BOOLEAN NOT NULL DEFAULT FALSE,
    rule_version_tag    TEXT NOT NULL DEFAULT 'v1-unverified-draft',
    is_published        BOOLEAN NOT NULL DEFAULT FALSE,
    published_at        TIMESTAMPTZ,
    last_cache_bust_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 22. QR codes (one stable public URL QR per published pharmacy)
CREATE TABLE IF NOT EXISTS qr_codes (
    qr_id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL UNIQUE REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    public_url          TEXT NOT NULL,
    url_version         INTEGER NOT NULL DEFAULT 1,
    qr_label_en         TEXT NOT NULL DEFAULT 'Pharmacy Information QR (Not a payment QR)',
    qr_label_hi         TEXT NOT NULL DEFAULT 'फार्मेसी सूचना QR (यह भुगतान QR नहीं है)',
    generated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 23. Review applications (onboarding submission queue)
CREATE TABLE IF NOT EXISTS review_applications (
    application_id      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    submitted_by        UUID NOT NULL REFERENCES users(user_id),
    assigned_admin_id   UUID REFERENCES users(user_id),
    rule_version_tag    TEXT NOT NULL DEFAULT 'v1-unverified-draft',
    status              TEXT NOT NULL DEFAULT 'submitted' CHECK (status IN (
                            'submitted',
                            'in_review',
                            'correction_requested',
                            'approved',
                            'rejected'
                        )),
    missing_fields_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    owner_declaration   TEXT,
    submitted_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    decided_at          TIMESTAMPTZ,
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_review_apps_pharmacy ON review_applications(pharmacy_id);
CREATE INDEX IF NOT EXISTS idx_review_apps_status ON review_applications(status);

-- 24. Review decisions (reasoned & audited admin actions)
CREATE TABLE IF NOT EXISTS review_decisions (
    decision_id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id      UUID REFERENCES review_applications(application_id) ON DELETE SET NULL,
    pharmacy_id         UUID NOT NULL REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    decided_by          UUID NOT NULL REFERENCES users(user_id),
    decision            TEXT NOT NULL CHECK (decision IN (
                            'approve',
                            'publish',
                            'reject',
                            'request_correction',
                            'suspend',
                            'restore',
                            'slug_change'
                        )),
    reason              TEXT NOT NULL,
    rule_version_tag    TEXT,
    decision_notes_private TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_review_decisions_pharmacy ON review_decisions(pharmacy_id, created_at DESC);

-- 25. Notifications (factual platform reminders, never government notices)
CREATE TABLE IF NOT EXISTS notifications (
    notification_id     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID REFERENCES pharmacies(pharmacy_id) ON DELETE CASCADE,
    recipient_user_id   UUID NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    category            TEXT NOT NULL CHECK (category IN (
                            'verification',
                            'submission',
                            'correction',
                            'approval',
                            'rejection',
                            'publication',
                            'stock_due',
                            'stock_overdue',
                            'licence_evidence',
                            'licence_review',
                            'pharmacist_consent',
                            'suspension',
                            'pricing_gap',
                            'domain_issue',
                            'qr_ready',
                            'support'
                        )),
    title_en            TEXT NOT NULL,
    title_hi            TEXT,
    body_en             TEXT NOT NULL,
    body_hi             TEXT,
    is_read             BOOLEAN NOT NULL DEFAULT FALSE,
    email_sent_at       TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_notifications_user ON notifications(recipient_user_id, is_read, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_notifications_pharmacy ON notifications(pharmacy_id, created_at DESC);

-- 26. Support cases (scoped access for support admins)
CREATE TABLE IF NOT EXISTS support_cases (
    case_id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID REFERENCES pharmacies(pharmacy_id) ON DELETE SET NULL,
    created_by          UUID NOT NULL REFERENCES users(user_id),
    assigned_admin_id   UUID REFERENCES users(user_id),
    subject             TEXT NOT NULL,
    description         TEXT NOT NULL,
    priority            TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('low', 'normal', 'high')),
    status              TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'in_progress', 'escalated', 'resolved', 'closed')),
    resolution_note     TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_support_cases_assigned ON support_cases(assigned_admin_id, status);
CREATE INDEX IF NOT EXISTS idx_support_cases_pharmacy ON support_cases(pharmacy_id);

-- 27. Audit logs (append-only)
CREATE TABLE IF NOT EXISTS audit_logs (
    audit_id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pharmacy_id         UUID REFERENCES pharmacies(pharmacy_id) ON DELETE SET NULL,
    actor_user_id       UUID REFERENCES users(user_id) ON DELETE SET NULL,
    actor_role          TEXT,
    action              TEXT NOT NULL,
    entity_type         TEXT NOT NULL,
    entity_id           TEXT,
    before_json         JSONB,
    after_json          JSONB,
    reason              TEXT,
    request_id          TEXT,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_logs_pharmacy ON audit_logs(pharmacy_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_logs_actor ON audit_logs(actor_user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_logs_action ON audit_logs(action, created_at DESC);

-- 28. Public contact inquiries (general platform inquiries, NO patient medical info)
CREATE TABLE IF NOT EXISTS contact_inquiries (
    inquiry_id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name                TEXT NOT NULL,
    email               TEXT NOT NULL,
    phone               TEXT,
    organization        TEXT,
    topic               TEXT NOT NULL DEFAULT 'general',
    message             TEXT NOT NULL,
    status              TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'reviewed', 'closed')),
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed baseline reserved slugs (idempotent)
INSERT INTO reserved_slugs (slug, reason) VALUES
    ('www', 'Core platform hostname'),
    ('admin', 'Platform admin dashboard'),
    ('app', 'Platform application'),
    ('api', 'Backend API service'),
    ('dashboard', 'Owner dashboard'),
    ('auth', 'Authentication service'),
    ('mail', 'Email service'),
    ('support', 'Support portal'),
    ('help', 'Help documentation'),
    ('billing', 'Reserved platform function'),
    ('status', 'Service status'),
    ('static', 'Static assets'),
    ('assets', 'Media assets'),
    ('cdn', 'Content delivery'),
    ('docs', 'Documentation'),
    ('legal', 'Legal notices'),
    ('privacy', 'Privacy policy'),
    ('terms', 'Terms of service'),
    ('upfsda', 'Prevent impersonation of government body'),
    ('fsda', 'Prevent impersonation of government body'),
    ('gov', 'Prevent impersonation of government body'),
    ('india', 'Prevent impersonation'),
    ('pharmaconnect', 'Platform brand name')
ON CONFLICT (slug) DO NOTHING;

-- Seed default configurable platform settings
INSERT INTO platform_settings (setting_key, setting_value, description) VALUES
    ('default_stock_interval_days', '7'::jsonb, 'Configurable default interval in days for stock update reminders (verify against official directive before launch).'),
    ('slug_min_length', '3'::jsonb, 'Minimum allowed tenant slug length.'),
    ('slug_max_length', '48'::jsonb, 'Maximum allowed tenant slug length.'),
    ('regulatory_banner_en', '"Transparency information platform only. Not a government portal and not an online pharmacy. Platform review does not constitute government certification."'::jsonb, 'Platform disclaimer text in English.'),
    ('regulatory_banner_hi', '"यह केवल पारदर्शिता सूचना मंच है। यह सरकारी पोर्टल या ऑनलाइन फ़ार्मेसी नहीं है। प्लेटफ़ॉर्म समीक्षा को सरकारी प्रमाणन न मानें।"'::jsonb, 'Platform disclaimer text in Hindi.')
ON CONFLICT (setting_key) DO NOTHING;
