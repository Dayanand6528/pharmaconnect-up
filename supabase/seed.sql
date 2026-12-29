-- ==============================================================================
-- seed.sql — DEVELOPMENT ONLY SYNTHETIC SEED DATA
-- NEVER load into production. Uses non-routable placeholder emails (@example.invalid)
-- and placeholder domain references (PLATFORM_ROOT_DOMAIN).
-- Demo login password in local dev auth mode: DemoPass@2026! (argon2id hashed or dev-reset via API)
-- ==============================================================================

-- Users (UUIDs fixed for repeatable dev tests)
INSERT INTO users (user_id, email, phone, full_name, email_verified, phone_verified, preferred_lang, terms_accepted_at)
VALUES
    ('00000000-0000-4000-8000-000000000001', 'superadmin@example.invalid', '9000000001', 'Platform Super Admin (Dev)', TRUE, TRUE, 'en', NOW()),
    ('00000000-0000-4000-8000-000000000002', 'support@example.invalid', '9000000002', 'UP Support Reviewer (Dev)', TRUE, TRUE, 'en', NOW()),
    ('00000000-0000-4000-8000-000000000011', 'lucknow.owner@example.invalid', '9000000011', 'Rajesh Verma (Synthetic)', TRUE, TRUE, 'hi', NOW()),
    ('00000000-0000-4000-8000-000000000012', 'lucknow.staff@example.invalid', '9000000012', 'Anita Mishra (Synthetic)', TRUE, TRUE, 'hi', NOW()),
    ('00000000-0000-4000-8000-000000000021', 'hospital.owner@example.invalid', '9000000021', 'Dr. Arvind Tiwari (Synthetic)', TRUE, TRUE, 'en', NOW()),
    ('00000000-0000-4000-8000-000000000031', 'varanasi.owner@example.invalid', '9000000031', 'Sunita Gupta (Synthetic)', TRUE, FALSE, 'hi', NOW())
ON CONFLICT (user_id) DO NOTHING;

-- Roles
INSERT INTO user_roles (user_id, role_name) VALUES
    ('00000000-0000-4000-8000-000000000001', 'super_admin'),
    ('00000000-0000-4000-8000-000000000002', 'support_admin'),
    ('00000000-0000-4000-8000-000000000011', 'pharmacy_owner'),
    ('00000000-0000-4000-8000-000000000012', 'pharmacy_staff'),
    ('00000000-0000-4000-8000-000000000021', 'pharmacy_owner'),
    ('00000000-0000-4000-8000-000000000031', 'pharmacy_owner')
ON CONFLICT (user_id, role_name) DO NOTHING;

-- Regulatory Rules & Versions (configurable, explicitly marked unverified until legal sign-off)
INSERT INTO compliance_rules (rule_id, rule_code, title_en, title_hi, description_en, description_hi, category_scope) VALUES
    ('10000000-0000-4000-8000-000000000001', 'FIRM_IDENTITY', 'Registered Firm Name & Address', 'पंजीकृत फर्म का नाम और पता',
     'Display registered firm name, licence-holder name, and licensed premises address publicly.',
     'पंजीकृत फर्म का नाम, लाइसेंस धारक का नाम और लाइसेंस प्राप्त परिसर का पता सार्वजनिक रूप से प्रदर्शित करें।',
     ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary']),
    ('10000000-0000-4000-8000-000000000002', 'DRUG_LICENCES', 'Applicable Drug Licence Disclosures', 'लागू दवा लाइसेंस विवरण',
     'Maintain applicable drug licence numbers and private evidence for platform review.',
     'प्लेटफ़ॉर्म समीक्षा के लिए लागू दवा लाइसेंस नंबर और निजी प्रमाण सुरक्षित रखें।',
     ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary']),
    ('10000000-0000-4000-8000-000000000003', 'PHARMACIST_RECORD', 'Registered Pharmacist Details', 'पंजीकृत फार्मासिस्ट विवरण',
     'List registered pharmacist name and State Pharmacy Council registration number. Photo requires explicit consent.',
     'पंजीकृत फार्मासिस्ट का नाम और राज्य फार्मेसी परिषद पंजीकरण संख्या दर्ज करें। फोटो के लिए स्पष्ट सहमति अनिवार्य है।',
     ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary']),
    ('10000000-0000-4000-8000-000000000004', 'WEEKLY_STOCK_LIST', 'Weekly Medicine Availability List', 'साप्ताहिक दवा उपलब्धता सूची',
     'Publish medicine availability list and update at least every 7 days (configurable). Show Last Updated date.',
     'दवा उपलब्धता सूची प्रकाशित करें और कम से कम हर 7 दिनों में अपडेट करें। अंतिम अपडेट तिथि दिखाएं।',
     ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary']),
    ('10000000-0000-4000-8000-000000000005', 'HOSPITAL_PTR_PTC', 'Conditional PTR/PTC Pricing (Hospital / In-Patient)', 'सशर्त PTR/PTC मूल्य सूची (अस्पताल / इन-पेशेंट)',
     'Applicable only when confirmed rules require hospital/in-patient pricing disclosure. Never fabricate PTR/PTC.',
     'केवल तब लागू जब पुष्टि किए गए नियमों में अस्पताल/इन-पेशेंट मूल्य प्रकटीकरण आवश्यक हो। PTR/PTC मन से न बनाएं।',
     ARRAY['hospital_inpatient', 'nursing_home']),
    ('10000000-0000-4000-8000-000000000006', 'COUNTER_QR_POSTER', 'Counter Information QR Code', 'काउंटर सूचना QR कोड',
     'Display a stable transparency information QR code at the counter (clearly distinct from payment QR).',
     'काउंटर पर एक स्थिर पारदर्शिता सूचना QR कोड प्रदर्शित करें (भुगतान QR से स्पष्ट रूप से अलग)।',
     ARRAY['standalone_retail', 'hospital_inpatient', 'nursing_home', 'clinic_dispensary'])
ON CONFLICT (rule_id) DO NOTHING;

INSERT INTO compliance_rule_versions (rule_version_id, rule_id, version_number, is_required, publicly_visible, effective_from, source_status, source_note, config_json) VALUES
    ('11000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000001', 1, TRUE, TRUE, '2026-11-01', 'unverified_assumption', 'Verify against original UP FSDA notification prior to launch.', '{}'::jsonb),
    ('11000000-0000-4000-8000-000000000002', '10000000-0000-4000-8000-000000000002', 1, TRUE, TRUE, '2026-11-01', 'unverified_assumption', 'Verify applicable licence forms and retention terminology.', '{}'::jsonb),
    ('11000000-0000-4000-8000-000000000003', '10000000-0000-4000-8000-000000000003', 1, TRUE, TRUE, '2026-11-01', 'unverified_assumption', 'Explicit photo consent required under privacy review.', '{"photo_requires_consent": true}'::jsonb),
    ('11000000-0000-4000-8000-000000000004', '10000000-0000-4000-8000-000000000004', 1, TRUE, TRUE, '2026-11-01', 'unverified_assumption', 'Confirm required update cadence before launch.', '{"interval_days": 7}'::jsonb),
    ('11000000-0000-4000-8000-000000000005', '10000000-0000-4000-8000-000000000005', 1, TRUE, TRUE, '2026-11-01', 'pending_legal_review', 'Disabled by default for standalone retail pharmacies.', '{"categories": ["hospital_inpatient", "nursing_home"]}'::jsonb),
    ('11000000-0000-4000-8000-000000000006', '10000000-0000-4000-8000-000000000006', 1, TRUE, TRUE, '2026-11-01', 'unverified_assumption', 'Distinguish strictly from UPI/payment QR codes.', '{}'::jsonb)
ON CONFLICT (rule_version_id) DO NOTHING;

-- Synthetic Pharmacies (3 tenants: published retail, published hospital with PTR/PTC, submitted draft)
INSERT INTO pharmacies (
    pharmacy_id, owner_user_id, registered_firm_name, public_display_name, pharmacy_category,
    ownership_type, licence_holder_name, licensed_premises_address, city_town, district, state, pincode,
    public_phone, public_email, opening_hours_note, opening_hours_note_hi, holiday_note, holiday_note_hi,
    website_slug, publication_status, stock_update_interval_days, last_stock_published_at, next_stock_due_at,
    pricing_disclosure_enabled, owner_declaration_accepted, owner_declaration_at, published_at
) VALUES
    (
        '20000000-0000-4000-8000-000000000001',
        '00000000-0000-4000-8000-000000000011',
        'Demo Gomti Medical Store (Synthetic)',
        'Gomti Medical Store',
        'standalone_retail',
        'proprietorship',
        'Rajesh Verma (Synthetic)',
        'Shop No. 14, Sample Market, Gomti Nagar, Lucknow, Uttar Pradesh 226010',
        'Lucknow',
        'Lucknow',
        'Uttar Pradesh',
        '226010',
        '+91-522-0000101',
        'contact-gomti@example.invalid',
        'Mon–Sat: 9:00 AM – 9:30 PM; Sun: 10:00 AM – 6:00 PM',
        'सोम–शनि: सुबह 9:00 – रात 9:30; रवि: सुबह 10:00 – शाम 6:00',
        'Closed on national holidays (please call ahead).',
        'राष्ट्रीय अवकाश पर बंद (कृपया आने से पहले कॉल करें)।',
        'gomti-medical-lucknow',
        'published',
        7,
        NOW() - INTERVAL '2 days',
        NOW() + INTERVAL '5 days',
        FALSE, -- Standalone retail: PTR/PTC NOT enabled by default
        TRUE,
        NOW() - INTERVAL '10 days',
        NOW() - INTERVAL '10 days'
    ),
    (
        '20000000-0000-4000-8000-000000000002',
        '00000000-0000-4000-8000-000000000021',
        'Demo Awadh Care Hospital Pharmacy (Synthetic)',
        'Awadh Care Hospital Pharmacy',
        'hospital_inpatient',
        'trust_hospital',
        'Awadh Care Medical Trust (Synthetic)',
        'Ground Floor, In-Patient Block, Sample Road, Prayagraj, Uttar Pradesh 211001',
        'Prayagraj',
        'Prayagraj',
        'Uttar Pradesh',
        '211001',
        '+91-532-0000202',
        'pharmacy-awadh@example.invalid',
        'Open 24 hours for in-patient & hospital visitors',
        'इन-पेशेंट एवं अस्पताल आगंतुकों के लिए 24 घंटे खुला',
        'Open all days',
        'सभी दिन खुला',
        'awadh-hospital-pharmacy',
        'published',
        7,
        NOW() - INTERVAL '1 day',
        NOW() + INTERVAL '6 days',
        TRUE, -- Hospital/in-patient: PTR/PTC conditional table enabled
        TRUE,
        NOW() - INTERVAL '14 days',
        NOW() - INTERVAL '14 days'
    ),
    (
        '20000000-0000-4000-8000-000000000003',
        '00000000-0000-4000-8000-000000000031',
        'Demo Kashi Wellness Chemist (Synthetic)',
        'Kashi Wellness Chemist',
        'standalone_retail',
        'partnership',
        'Sunita Gupta (Synthetic)',
        '22/5 Sample Chowk, Lanka, Varanasi, Uttar Pradesh 221005',
        'Varanasi',
        'Varanasi',
        'Uttar Pradesh',
        '221005',
        '+91-542-0000303',
        'kashi-wellness@example.invalid',
        'Mon–Sun: 8:30 AM – 9:00 PM',
        'सोम–रवि: सुबह 8:30 – रात 9:00',
        NULL,
        NULL,
        'kashi-wellness-varanasi',
        'submitted', -- Pending review: MUST NOT resolve publicly!
        7,
        NULL,
        NULL,
        FALSE,
        TRUE,
        NOW() - INTERVAL '1 day',
        NULL
    )
ON CONFLICT (pharmacy_id) DO NOTHING;

-- Members
INSERT INTO pharmacy_members (pharmacy_id, user_id, member_role, can_edit_profile, can_manage_stock, can_import_stock, can_manage_pricing, can_manage_staff) VALUES
    ('20000000-0000-4000-8000-000000000001', '00000000-0000-4000-8000-000000000011', 'owner', TRUE, TRUE, TRUE, TRUE, TRUE),
    ('20000000-0000-4000-8000-000000000001', '00000000-0000-4000-8000-000000000012', 'staff', FALSE, TRUE, TRUE, FALSE, FALSE),
    ('20000000-0000-4000-8000-000000000002', '00000000-0000-4000-8000-000000000021', 'owner', TRUE, TRUE, TRUE, TRUE, TRUE),
    ('20000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000031', 'owner', TRUE, TRUE, TRUE, TRUE, TRUE)
ON CONFLICT (pharmacy_id, user_id) DO NOTHING;

-- Tenant domains (using PLATFORM_ROOT_DOMAIN placeholder)
INSERT INTO tenant_domains (pharmacy_id, hostname, domain_type, slug, verification_status, domain_status, is_primary, verified_at) VALUES
    ('20000000-0000-4000-8000-000000000001', 'gomti-medical-lucknow.platform_root_domain', 'subdomain', 'gomti-medical-lucknow', 'verified', 'active', TRUE, NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000002', 'awadh-hospital-pharmacy.platform_root_domain', 'subdomain', 'awadh-hospital-pharmacy', 'verified', 'active', TRUE, NOW() - INTERVAL '14 days'),
    ('20000000-0000-4000-8000-000000000003', 'kashi-wellness-varanasi.platform_root_domain', 'subdomain', 'kashi-wellness-varanasi', 'pending', 'inactive', TRUE, NULL)
ON CONFLICT (hostname) DO NOTHING;

-- Public websites & QR codes for published tenants
INSERT INTO public_websites (pharmacy_id, slug, default_lang, show_pricing_table, is_published, published_at) VALUES
    ('20000000-0000-4000-8000-000000000001', 'gomti-medical-lucknow', 'en', FALSE, TRUE, NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000002', 'awadh-hospital-pharmacy', 'en', TRUE, TRUE, NOW() - INTERVAL '14 days')
ON CONFLICT (pharmacy_id) DO NOTHING;

INSERT INTO qr_codes (pharmacy_id, public_url, url_version) VALUES
    ('20000000-0000-4000-8000-000000000001', 'https://gomti-medical-lucknow.PLATFORM_ROOT_DOMAIN', 1),
    ('20000000-0000-4000-8000-000000000002', 'https://awadh-hospital-pharmacy.PLATFORM_ROOT_DOMAIN', 1)
ON CONFLICT (pharmacy_id) DO NOTHING;

-- Drug licences (multiple forms per pharmacy; synthetic numbers clearly labelled DEMO)
INSERT INTO drug_licenses (licence_id, pharmacy_id, licence_form_type, licence_number, licence_holder_name, issuing_authority, issue_date, validity_type, valid_until, renewal_status, private_evidence_path, verification_status, reviewed_by, reviewed_at) VALUES
    ('30000000-0000-4000-8000-000000000001', '20000000-0000-4000-8000-000000000001', 'Form 20 (Retail)', 'DEMO-UP-LKO-20-001234', 'Rajesh Verma (Synthetic)', 'UP FSDA (Sample)', '2022-04-01', 'perpetual_retention', NULL, 'active', 'private/gomti/form20.pdf', 'platform_reviewed', '00000000-0000-4000-8000-000000000001', NOW() - INTERVAL '10 days'),
    ('30000000-0000-4000-8000-000000000002', '20000000-0000-4000-8000-000000000001', 'Form 21 (Schedule C/C1)', 'DEMO-UP-LKO-21-001235', 'Rajesh Verma (Synthetic)', 'UP FSDA (Sample)', '2022-04-01', 'date_bound', '2027-03-31', 'active', 'private/gomti/form21.pdf', 'platform_reviewed', '00000000-0000-4000-8000-000000000001', NOW() - INTERVAL '10 days'),
    ('30000000-0000-4000-8000-000000000003', '20000000-0000-4000-8000-000000000002', 'Form 20 (Hospital Pharmacy)', 'DEMO-UP-PRY-20-009876', 'Awadh Care Medical Trust (Synthetic)', 'UP FSDA (Sample)', '2023-01-15', 'perpetual_retention', NULL, 'active', 'private/awadh/form20.pdf', 'platform_reviewed', '00000000-0000-4000-8000-000000000001', NOW() - INTERVAL '14 days'),
    ('30000000-0000-4000-8000-000000000004', '20000000-0000-4000-8000-000000000003', 'Form 20 (Retail)', 'DEMO-UP-VNS-20-004567', 'Sunita Gupta (Synthetic)', 'UP FSDA (Sample)', '2024-06-01', 'date_bound', '2029-05-31', 'active', 'private/kashi/form20.pdf', 'pending', NULL, NULL)
ON CONFLICT (licence_id) DO NOTHING;

-- Pharmacists + consent records
INSERT INTO pharmacists (pharmacist_id, pharmacy_id, full_name, qualification, state_pharmacy_council, registration_number, shift_note, is_active, verification_status, publication_status, public_photo_path) VALUES
    ('40000000-0000-4000-8000-000000000001', '20000000-0000-4000-8000-000000000001', 'Amit Kumar Sharma (Synthetic)', 'B.Pharm', 'Uttar Pradesh State Pharmacy Council', 'DEMO-UPSPC-10452', 'Morning & Afternoon (9:00 AM – 5:00 PM)', TRUE, 'platform_reviewed', 'published', NULL),
    ('40000000-0000-4000-8000-000000000002', '20000000-0000-4000-8000-000000000002', 'Neha Srivastava (Synthetic)', 'M.Pharm', 'Uttar Pradesh State Pharmacy Council', 'DEMO-UPSPC-20918', 'General Shift (8:00 AM – 4:00 PM)', TRUE, 'platform_reviewed', 'published', NULL),
    ('40000000-0000-4000-8000-000000000003', '20000000-0000-4000-8000-000000000002', 'Vikas Yadav (Synthetic)', 'D.Pharm', 'Uttar Pradesh State Pharmacy Council', 'DEMO-UPSPC-21304', 'Evening & Night Rotation', TRUE, 'platform_reviewed', 'published', NULL)
ON CONFLICT (pharmacist_id) DO NOTHING;

INSERT INTO pharmacist_consents (consent_id, pharmacy_id, pharmacist_id, consent_granted, consent_text_version, consent_text_snapshot, recorded_by, consented_at) VALUES
    ('41000000-0000-4000-8000-000000000001', '20000000-0000-4000-8000-000000000001', '40000000-0000-4000-8000-000000000001', FALSE, 'v1.0', 'Pharmacist opted not to display photograph publicly; only name and registration number are displayed.', '00000000-0000-4000-8000-000000000011', NOW() - INTERVAL '10 days'),
    ('41000000-0000-4000-8000-000000000002', '20000000-0000-4000-8000-000000000002', '40000000-0000-4000-8000-000000000002', TRUE, 'v1.0', 'I explicitly consent to display my approved photograph alongside my name and registration number on this public pharmacy page.', '00000000-0000-4000-8000-000000000021', NOW() - INTERVAL '14 days')
ON CONFLICT (consent_id) DO NOTHING;

-- Shared reference medicine catalogue (synthetic generic sample items)
INSERT INTO medicines (medicine_id, pharmacy_id, medicine_name, brand_name, generic_name, composition, strength, dosage_form, pack_size, manufacturer) VALUES
    ('50000000-0000-4000-8000-000000000001', NULL, 'Paracetamol Tablet 500mg', 'SamplePara 500', 'Paracetamol', 'Paracetamol IP 500 mg', '500 mg', 'Tablet', 'Strip of 15', 'Sample Pharma Ltd.'),
    ('50000000-0000-4000-8000-000000000002', NULL, 'Oral Rehydration Salts (ORS)', 'SampleORS', 'ORS WHO Formula', 'Sodium Chloride, Potassium Chloride, Sodium Citrate, Dextrose', '21.8 g', 'Sachet', '1 Sachet', 'Sample Health Labs'),
    ('50000000-0000-4000-8000-000000000003', NULL, 'Amoxicillin Capsule 500mg', 'SampleMox 500', 'Amoxicillin', 'Amoxicillin Trihydrate IP 500 mg', '500 mg', 'Capsule', 'Strip of 10', 'Sample Generics India'),
    ('50000000-0000-4000-8000-000000000004', NULL, 'Pantoprazole Tablet 40mg', 'SamplePan 40', 'Pantoprazole', 'Pantoprazole Sodium IP 40 mg', '40 mg', 'Tablet', 'Strip of 15', 'Sample BioMed'),
    ('50000000-0000-4000-8000-000000000005', NULL, 'Metformin Tablet 500mg', 'SampleMet 500', 'Metformin', 'Metformin Hydrochloride IP 500 mg', '500 mg', 'Tablet', 'Strip of 15', 'Sample Care Pharma'),
    ('50000000-0000-4000-8000-000000000006', NULL, 'Cetirizine Tablet 10mg', 'SampleCet 10', 'Cetirizine', 'Cetirizine Hydrochloride IP 10 mg', '10 mg', 'Tablet', 'Strip of 10', 'Sample Pharma Ltd.')
ON CONFLICT (medicine_id) DO NOTHING;

-- Inventory (NOTE: private_quantity, private_batch_number, private_expiry_date are NEVER returned publicly)
INSERT INTO pharmacy_inventory (pharmacy_id, medicine_id, availability_status, public_visible, show_mrp_publicly, mrp_amount, private_quantity, private_batch_number, private_expiry_date, last_verified_at, published_at) VALUES
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000001', 'in_stock', TRUE, FALSE, 24.50, 120, 'BATCH-A1', '2028-05-31', NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000002', 'in_stock', TRUE, FALSE, 21.00, 85, 'BATCH-B2', '2027-11-30', NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000003', 'temporarily_unavailable', TRUE, FALSE, 82.00, 0, NULL, NULL, NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000004', 'in_stock', TRUE, FALSE, 155.00, 40, 'BATCH-D4', '2028-01-31', NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000005', 'out_of_stock', TRUE, FALSE, 38.00, 0, NULL, NULL, NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '50000000-0000-4000-8000-000000000006', 'in_stock', TRUE, FALSE, 19.50, 64, 'BATCH-F6', '2028-08-31', NOW() - INTERVAL '2 days', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000001', 'in_stock', TRUE, TRUE, 24.50, 300, 'HB-01', '2028-06-30', NOW() - INTERVAL '1 day', NOW() - INTERVAL '1 day'),
    ('20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000003', 'in_stock', TRUE, TRUE, 82.00, 150, 'HB-02', '2028-02-28', NOW() - INTERVAL '1 day', NOW() - INTERVAL '1 day'),
    ('20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000004', 'in_stock', TRUE, TRUE, 155.00, 210, 'HB-03', '2028-04-30', NOW() - INTERVAL '1 day', NOW() - INTERVAL '1 day')
ON CONFLICT (pharmacy_id, medicine_id) DO NOTHING;

-- Conditional Hospital/In-Patient PTR/PTC Pricing (ONLY for hospital pharmacy; synthetic sample figures)
INSERT INTO hospital_medicine_prices (price_id, pharmacy_id, medicine_id, manufacturer, brand_name, generic_composition, strength, pack_size, ptr_amount, ptc_amount, mrp_amount, effective_date, private_invoice_ref, verification_status, public_visible) VALUES
    ('60000000-0000-4000-8000-000000000001', '20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000001', 'Sample Pharma Ltd.', 'SamplePara 500', 'Paracetamol IP 500 mg', '500 mg', 'Strip of 15', 14.20, 16.50, 24.50, CURRENT_DATE, 'PRIV-INV-DEMO-001', 'platform_reviewed', TRUE),
    ('60000000-0000-4000-8000-000000000002', '20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000003', 'Sample Generics India', 'SampleMox 500', 'Amoxicillin Trihydrate IP 500 mg', '500 mg', 'Strip of 10', 48.00, 54.00, 82.00, CURRENT_DATE, 'PRIV-INV-DEMO-002', 'platform_reviewed', TRUE),
    ('60000000-0000-4000-8000-000000000003', '20000000-0000-4000-8000-000000000002', '50000000-0000-4000-8000-000000000004', 'Sample BioMed', 'SamplePan 40', 'Pantoprazole Sodium IP 40 mg', '40 mg', 'Strip of 15', 79.50, 89.00, 155.00, CURRENT_DATE, 'PRIV-INV-DEMO-003', 'platform_reviewed', TRUE)
ON CONFLICT (price_id) DO NOTHING;

-- Review Application for pending Varanasi tenant
INSERT INTO review_applications (application_id, pharmacy_id, submitted_by, rule_version_tag, status, missing_fields_json, owner_declaration) VALUES
    ('70000000-0000-4000-8000-000000000001', '20000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000031', 'v1-unverified-draft', 'submitted', '["pharmacist_record", "initial_stock_list"]'::jsonb, 'I confirm the submitted information is accurate to the best of my knowledge (synthetic demo record).')
ON CONFLICT (application_id) DO NOTHING;

-- Compliance / Platform Checklist rows for Gomti Medical
INSERT INTO compliance_checks (pharmacy_id, rule_id, rule_version_id, applicability, status, last_checked_at) VALUES
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000001', '11000000-0000-4000-8000-000000000001', 'applicable', 'platform_reviewed', NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000002', '11000000-0000-4000-8000-000000000002', 'applicable', 'platform_reviewed', NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000003', '11000000-0000-4000-8000-000000000003', 'applicable', 'platform_reviewed', NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000004', '11000000-0000-4000-8000-000000000004', 'applicable', 'platform_reviewed', NOW() - INTERVAL '2 days'),
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000005', '11000000-0000-4000-8000-000000000005', 'not_applicable', 'not_applicable', NOW() - INTERVAL '10 days'),
    ('20000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000006', '11000000-0000-4000-8000-000000000006', 'applicable', 'platform_reviewed', NOW() - INTERVAL '10 days')
ON CONFLICT (pharmacy_id, rule_id) DO NOTHING;

-- Initial notification (factual platform reminder)
INSERT INTO notifications (pharmacy_id, recipient_user_id, category, title_en, title_hi, body_en, body_hi) VALUES
    ('20000000-0000-4000-8000-000000000001', '00000000-0000-4000-8000-000000000011', 'qr_ready',
     'Information QR & poster ready',
     'सूचना QR और पोस्टर तैयार है',
     'Your stable public pharmacy URL QR code and printable counter poster are ready to download from your dashboard. This is a platform reminder, not a government notice.',
     'आपका स्थिर सार्वजनिक फार्मेसी QR कोड और प्रिंट करने योग्य काउंटर पोस्टर डैशबोर्ड से डाउनलोड के लिए तैयार है। यह प्लेटफ़ॉर्म अनुस्मारक है, सरकारी सूचना नहीं।')
ON CONFLICT DO NOTHING;

-- Initial stock snapshot
INSERT INTO stock_snapshots (pharmacy_id, published_by, published_at, next_due_at, item_count, in_stock_count, out_of_stock_count, snapshot_data) VALUES
    ('20000000-0000-4000-8000-000000000001', '00000000-0000-4000-8000-000000000011', NOW() - INTERVAL '2 days', NOW() + INTERVAL '5 days', 6, 4, 1,
     '[{"medicine_name":"Paracetamol Tablet 500mg","availability_status":"in_stock"},{"medicine_name":"Oral Rehydration Salts (ORS)","availability_status":"in_stock"},{"medicine_name":"Amoxicillin Capsule 500mg","availability_status":"temporarily_unavailable"},{"medicine_name":"Pantoprazole Tablet 40mg","availability_status":"in_stock"},{"medicine_name":"Metformin Tablet 500mg","availability_status":"out_of_stock"},{"medicine_name":"Cetirizine Tablet 10mg","availability_status":"in_stock"}]'::jsonb)
ON CONFLICT DO NOTHING;

-- Audit seed event
INSERT INTO audit_logs (pharmacy_id, actor_user_id, actor_role, action, entity_type, entity_id, reason) VALUES
    ('20000000-0000-4000-8000-000000000001', '00000000-0000-4000-8000-000000000001', 'super_admin', 'tenant.publish', 'pharmacy', '20000000-0000-4000-8000-000000000001', 'Synthetic development seed publication (platform reviewed only).')
ON CONFLICT DO NOTHING;
