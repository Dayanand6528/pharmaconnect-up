# Deployment Guide

This platform uses **one shared frontend deployment**, **one shared Rust Axum API service**, and **one central PostgreSQL / Supabase database**.

> Do **not** attempt to deploy the persistent Rust Axum server inside Vercel serverless functions. Host the React SPA on Vercel (or any static host) and the Rust Axum API on a Rust-compatible container host (e.g., Fly.io, Railway, Render Docker, AWS ECS, DigitalOcean App Platform, or VPS with systemd + reverse proxy).

## 1. Database (Supabase / PostgreSQL 15+)
1. Create a Supabase project (or managed PostgreSQL 15+/16+).
2. Run migrations in order:
   - `supabase/migrations/0001_initial_schema.sql`
   - `supabase/migrations/0002_rls_policies.sql`
   - `supabase/migrations/0003_storage_buckets.sql`
3. Do **not** run `supabase/seed.sql` in production.
4. Configure automated daily backups and test point-in-time recovery before launch.

## 2. Rust Axum API Service (Docker)
Build and deploy `backend/Dockerfile`:
- Set environment variables from `backend/.env.example` (with real secrets injected via the host's secret manager):
  - `PLATFORM_ROOT_DOMAIN`
  - `DATABASE_URL`
  - `SUPABASE_JWT_SECRET`
  - `CORS_ALLOWED_ORIGINS=https://PLATFORM_ROOT_DOMAIN,https://*.PLATFORM_ROOT_DOMAIN`
  - `AUTH_ALLOW_LOCAL_DEV_TOKENS=false` (CRITICAL for production!)
  - `ALLOW_DEV_LOCALHOST_TENANTS=false`
- Configure readiness probe: `GET /ready` and liveness probe: `GET /health`.

## 3. React + TypeScript Frontend (Vercel)
1. Set project Root Directory to `frontend`.
2. Build command: `npm run build` · Output directory: `dist`.
3. `frontend/vercel.json` is preconfigured with SPA rewrites and security headers (`X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Vary: Host`).
4. Set public env variables only:
   - `VITE_API_BASE_URL=https://API_BASE_URL`
   - `VITE_PLATFORM_ROOT_DOMAIN=PLATFORM_ROOT_DOMAIN`
   - `VITE_DEFAULT_LANGUAGE=en`
5. Never place `SUPABASE_SERVICE_ROLE_KEY`, `SUPABASE_JWT_SECRET`, or `DATABASE_URL` in frontend env vars.

## 4. Load Testing & Performance Notes
Do not claim throughput or latency improvements without measured load-test runs against the deployed staging environment (e.g., using `wrk`, `oha`, or `k6` against `/health`, `/api/v1/public/pharmacy?host=...`, and cached vs. uncached tenant responses).
