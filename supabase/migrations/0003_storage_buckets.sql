-- ==============================================================================
-- 0003_storage_buckets.sql
-- Supabase Storage bucket definitions (run in Supabase environment).
-- Private bucket holds ALL sensitive evidence: drug licences, pharmacist
-- certificates, original photos, consent forms, and procurement invoices.
-- Public bucket holds ONLY explicitly consented, approved public derivatives.
-- ==============================================================================

-- Note: Guarded so standalone PostgreSQL 16 without Supabase `storage` schema
-- can still apply migrations cleanly during local development/testing.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.schemata WHERE schema_name = 'storage') THEN
        INSERT INTO storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
        VALUES
            (
                'pharmacy-private-docs',
                'pharmacy-private-docs',
                FALSE,
                5242880,
                ARRAY['application/pdf', 'image/jpeg', 'image/png', 'image/webp']
            ),
            (
                'pharmacy-public-media',
                'pharmacy-public-media',
                TRUE,
                2097152,
                ARRAY['image/jpeg', 'image/png', 'image/webp']
            )
        ON CONFLICT (id) DO UPDATE SET
            public = EXCLUDED.public,
            file_size_limit = EXCLUDED.file_size_limit,
            allowed_mime_types = EXCLUDED.allowed_mime_types;

        -- Private bucket: NO anonymous read; authorized via short-lived signed URLs from Rust API.
        DROP POLICY IF EXISTS private_docs_deny_anon ON storage.objects;
        CREATE POLICY private_docs_deny_anon ON storage.objects
            FOR SELECT USING (
                bucket_id <> 'pharmacy-private-docs'
                OR auth.role() = 'service_role'
            );
    ELSE
        RAISE NOTICE 'Supabase storage schema not found; skipping bucket setup (use STORAGE_BACKEND=local in Rust API).';
    END IF;
END $$;
