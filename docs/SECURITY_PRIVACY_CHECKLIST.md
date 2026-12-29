# Security & Privacy Checklist

## Access Control & Tenant Isolation
- [x] Every tenant-owned table includes `pharmacy_id` and PostgreSQL Row Level Security enabled (`0002_rls_policies.sql`).
- [x] Rust API validates JWT and resolves membership/role from PostgreSQL on every protected endpoint (never trusts browser-supplied tenant IDs or roles).
- [x] Public endpoints query strictly allowlisted SQL views (`v_public_*`) — zero private evidence paths, quantities, batch numbers, expiry dates, invoice refs, or audit logs exposed.
- [x] Automated RLS test script (`scripts/test_db_rls.sql`) checks anon, cross-tenant owner, super admin, and consent withdrawal isolation.

## Hostname & Cache Safety
- [x] Hostname normalization rejects ports/trailing dots/slashes/commas/`@`/consecutive hyphens/nested subdomains/reserved slugs.
- [x] Unknown, draft, rejected, and suspended tenants never fall back to another tenant.
- [x] Cache keys are namespaced per normalized host, carry `Vary: Host, X-Tenant-Host`, and invalidate immediately on publish, suspend, stock update, slug change, or consent withdrawal.

## File Upload & Private Storage
- [x] Extension allowlist (`pdf`, `jpg`, `jpeg`, `png`, `webp`, `csv`, `xlsx`) + magic-byte content check + max size limit.
- [x] Path traversal rejected (`..`, absolute paths, prefixes).
- [x] Private files served only via short-lived HMAC-signed URLs (`SIGNED_URL_TTL_SECONDS`).
- [ ] **Pre-launch action:** Integrate ClamAV / managed cloud malware scanning pipeline for uploaded evidence files.

## Privacy & Regulatory Safeguards
- [x] Zero patient accounts, prescriptions, or medical records collected.
- [x] Pharmacist photos gated by explicit, versioned, withdrawable consent ledger.
- [x] No Aadhaar, PAN, personal home address, or bank details fields.
- [x] `AUTH_ALLOW_LOCAL_DEV_TOKENS=false` enforced in production deployment checklist.

## Backup & Restore Testing
- [ ] Enable automated daily PostgreSQL backups + WAL archiving on production Supabase/Postgres host.
- [ ] Run a quarterly restore drill into an isolated staging DB and verify row counts, RLS policies, and application `/ready`.
