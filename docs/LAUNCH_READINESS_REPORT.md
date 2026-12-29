# Launch Readiness Report & Measured Test Results

Generated on: **2026-12-28** (local verification environment; **not** a production load test).

## 1. Automated Verification Summary

| Layer | Check | Result |
| --- | --- | --- |
| **PostgreSQL 16.6** | `0001_initial_schema.sql`, `0002_rls_policies.sql`, `0003_storage_buckets.sql`, `seed.sql` | **PASS** (0 errors) |
| **PostgreSQL RLS** | `scripts/test_db_rls.sql` (anon isolation, cross-tenant Owner A→B block, super_admin read, consent-off photo gate) | **4/4 PASS** |
| **Rust Compiler** | `cargo build --manifest-path backend/Cargo.toml` (`rustc 1.101.0`, `stable-x86_64-pc-windows-gnu`) | **PASS** (0 errors, 0 warnings) |
| **Rust Test Suite** | `cargo test --manifest-path backend/Cargo.toml` (`tests/core_tests.rs`) | **8/8 PASS** (`0.05s`) |
| **Live API + PG16 E2E** | `/ready`, directory, cache MISS/HIT, zero private leak, retail vs hospital PTR/PTC, 404 on draft/unknown/reserved, `upfsda` block, `qr.svg`, `poster.pdf`, 403 cross-tenant & RBAC | **PASS** (all checks) |
| **Frontend TypeScript** | `pnpm --dir frontend run typecheck` (`tsc --noEmit`) | **PASS** (0 errors) |
| **Frontend Unit Tests** | `pnpm --dir frontend run test` (`vitest run`, `src/lib/hostname.test.ts`) | **5/5 PASS** |
| **Frontend Build** | `pnpm --dir frontend run build` (`vite build`) | **PASS** (`5.05s`, JS `325.21 kB` / `96.85 kB` gzip) |
| **Policy/Domain Audit** | Scan across 78 source/doc files for hardcoded real domains, e-commerce flows, fake govt claims, live status bars | **PASS** (hits only inside explicit disclaimers/exclusions) |
| **Templates** | `scripts/generate_templates.py` → CSV & XLSX templates in `templates/` & `frontend/public/templates/` | **PASS** (5 rows) |

## 2. Measured Local Latency (Debug Build, Loopback, No HTTP Keep-Alive)

Measured via `e2e_verify.py` against local `pharmaconnect-api.exe` (**unoptimized debug build**) connected to local PostgreSQL 16.6:
- First cached tenant request (`X-Cache: MISS`): **`46.30 ms`**
- Immediate second request (`X-Cache: HIT`): **`6.25 ms`**
- 100 sequential cached requests (`/api/v1/public/pharmacy?host=gomti-medical-lucknow.PLATFORM_ROOT_DOMAIN`):
  - `avg = 13.05 ms` · `p50 = 13.07 ms` · `p95 = 27.66 ms` · `min = 3.38 ms` · `max = 30.82 ms`
- 50 sequential uncached DB-filtered requests (`...&search=para`):
  - `avg = 19.32 ms` · `p50 = 15.46 ms` · `p95 = 33.37 ms` · `min = 7.71 ms` · `max = 104.73 ms`

> **Caveat:** These are single-client loopback measurements on an unoptimized debug build and are **not** production concurrency/throughput benchmarks. Run `k6`/`oha`/`wrk` against a `--release` Docker deployment in staging before quoting production SLA/throughput numbers.

## 3. Known Limitations & Pre-Launch Blockers

1. **Regulatory verification required:** Obtain the original UP FSDA notification, verify effective date, pharmacy categories, exemptions, update cadence, and pricing obligations with UP FSDA / Drug Inspector, and complete Indian legal/privacy review (`docs/REGULATORY_ASSUMPTIONS.md`).
2. **Auth & Storage in production:** Set `AUTH_ALLOW_LOCAL_DEV_TOKENS=false` and `ALLOW_DEV_LOCALHOST_TENANTS=false`; wire production Supabase Auth JWKS/JWT verification and Supabase Storage signed URL API (currently local filesystem backend with HMAC signed URLs is implemented).
3. **Malware scanning:** Integrate ClamAV or managed cloud scanning before accepting untrusted production file uploads.
4. **SMTP email delivery:** Wire provider credentials for email reminders (currently in-dashboard notifications and the hourly Tokio overdue checker are active).
5. **Visual & device QA:** Capture UI screenshots, verify printed bilingual A4 counter posters on budget Android & iOS cameras, and run accessibility/screen-reader audit.
6. **Wildcard DNS & SSL:** Configure real domain values only in hosting/DNS dashboards (`docs/DNS_AND_SSL_GUIDE.md`), preserving existing MX/SPF/DKIM/DMARC records.
7. **Distributed rate limiter & cache:** Current in-memory `TenantCache` and `RateLimiter` work cleanly for a single API instance; add Redis/shared invalidation before running multiple horizontal API replicas.
