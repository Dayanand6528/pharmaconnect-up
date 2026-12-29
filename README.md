# PharmaConnect UP — Multi-Tenant Pharmacy Transparency Platform

Production-minded, multi-tenant public pharmacy information & transparency SaaS for Uttar Pradesh, India. Built with **Rust (Axum + Tokio + SQLx)**, **React + TypeScript (Vite + Tailwind CSS)**, and **PostgreSQL / Supabase (with strict RLS)**.

> **Scope & Disclaimer:** This is an information-transparency platform — **not** an online pharmacy, marketplace, delivery app, or government portal. No medicine ordering, carts, checkout, payments, prescriptions, or patient medical records exist. Regulatory assumptions reflect an unverified summary of a reported UP FSDA disclosure directive (referenced as 1 November 2026) and must be verified with UP FSDA and Indian legal/privacy counsel before launch.

## Architecture Overview

- **Backend:** `backend/` — Modular Rust Axum API (`Tokio`, `SQLx`, `Serde`, `Tower`, `Tracing`, `calamine`, `csv`, `qrcode`, `printpdf`).
- **Frontend:** `frontend/` — Shared React + TypeScript + Vite SPA (no Next.js) serving both the root platform and every tenant subdomain.
- **Database:** `supabase/migrations/` — 28-table PostgreSQL/Supabase schema with UUID keys, UTC timestamps, strict RLS policies, allowlisted public views, private storage buckets, and development-only synthetic seed data.
- **Domain Placeholders:** Strictly uses `PLATFORM_ROOT_DOMAIN`, `WILDCARD_DOMAIN`, `TENANT_SUBDOMAIN`, `CUSTOM_DOMAIN`, and `API_BASE_URL`.

## URL Patterns (Placeholders)

- Platform root: `https://PLATFORM_ROOT_DOMAIN`
- Owner dashboard: `https://PLATFORM_ROOT_DOMAIN/dashboard`
- Admin console: `https://PLATFORM_ROOT_DOMAIN/admin`
- Tenant public page: `https://TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN`

## Local Setup

1. Copy `.env.example` to `.env` (and optionally `backend/.env` / `frontend/.env`). Never commit secrets or real domains.
2. Create PostgreSQL database `pharmaconnect_up` and apply migrations:
   ```bash
   psql "$DATABASE_URL" -f supabase/migrations/0001_initial_schema.sql
   psql "$DATABASE_URL" -f supabase/migrations/0002_rls_policies.sql
   psql "$DATABASE_URL" -f supabase/migrations/0003_storage_buckets.sql
   psql "$DATABASE_URL" -f supabase/seed.sql   # development ONLY
   ```
3. Verify RLS isolation:
   ```bash
   psql "$DATABASE_URL" -f scripts/test_db_rls.sql
   ```
4. Start Rust API:
   ```bash
   cargo run --manifest-path backend/Cargo.toml
   ```
5. Install and start React frontend:
   ```bash
   npm --prefix frontend install
   npm --prefix frontend run dev
   ```
6. Preview seeded tenants locally without editing your hosts file:
   - `http://localhost:5173/?preview_tenant=gomti-medical-lucknow` (Standalone retail — PTR/PTC off)
   - `http://localhost:5173/?preview_tenant=awadh-hospital-pharmacy` (Hospital/in-patient — PTR/PTC on)

### Development-Only Seed Accounts (`AUTH_ALLOW_LOCAL_DEV_TOKENS=true`)
Password for synthetic `@example.invalid` seed accounts: `DemoPass@2026!`
- Super Admin: `superadmin@example.invalid`
- Support Admin: `support@example.invalid`
- Retail Pharmacy Owner: `lucknow.owner@example.invalid`
- Hospital Pharmacy Owner: `hospital.owner@example.invalid`

## Documentation Index

- [Architecture & Workflows](docs/ARCHITECTURE.md)
- [Wildcard DNS & SSL Guide](docs/DNS_AND_SSL_GUIDE.md)
- [Deployment Guide](docs/DEPLOYMENT_GUIDE.md)
- [Pharmacy Owner Guide](docs/OWNER_GUIDE.md)
- [Platform Admin Guide](docs/ADMIN_GUIDE.md)
- [Security & Privacy Checklist](docs/SECURITY_PRIVACY_CHECKLIST.md)
- [Regulatory Assumptions Register](docs/REGULATORY_ASSUMPTIONS.md)
- [QR Poster Specification](templates/qr_poster_spec.md)
