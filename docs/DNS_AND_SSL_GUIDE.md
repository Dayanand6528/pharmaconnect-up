# Wildcard DNS & SSL Operations Guide (Placeholders Only)

> **Never replace nameservers or delete existing records** without exporting a full DNS zone backup and completing a written migration plan. Always preserve existing `A`, `CNAME`, `MX`, `SPF`, `DKIM`, `DMARC`, and email-verification TXT records.

## Placeholder Reference

| Placeholder | Meaning |
| --- | --- |
| `PLATFORM_ROOT_DOMAIN` | Your root platform domain (set only in DNS/hosting dashboards & env vars) |
| `WILDCARD_DOMAIN` | `*.PLATFORM_ROOT_DOMAIN` |
| `TENANT_SUBDOMAIN` | Approved pharmacy slug (e.g., `gomti-medical-lucknow`) |
| `CUSTOM_DOMAIN` | Optional future tenant-owned hostname |
| `ROOT_DOMAIN_TARGET_FROM_HOST` | Exact apex target shown in your frontend host dashboard |
| `WILDCARD_CNAME_TARGET_FROM_HOST` | Exact wildcard CNAME target shown in your frontend host dashboard |
| `API_HOST_TARGET_FROM_HOST` | Exact target shown in your Rust API container host dashboard |

## Required DNS Records

1. **Root platform site** (preserve existing site if already live!):
   - `A` or `ALIAS` / `ANAME` on `@` → `ROOT_DOMAIN_TARGET_FROM_HOST`
2. **Wildcard tenant subdomains** (routes all tenant pages to the single shared frontend deployment):
   - `CNAME` on `*` → `WILDCARD_CNAME_TARGET_FROM_HOST`
   - Note: Wildcard DNS alone does NOT create websites. The Rust API strictly validates every incoming hostname against `reserved_slugs`, `tenant_domains`, and `publication_status = 'published'`.
3. **Rust Axum API service**:
   - `CNAME` on `api` → `API_HOST_TARGET_FROM_HOST` (maps `https://API_BASE_URL`)
4. **Records to LEAVE UNTOUCHED**:
   - All `MX` records
   - All `TXT` records for SPF (`v=spf1 ...`), DKIM (`*._domainkey`), DMARC (`_dmarc`), and provider verification tokens

## Wildcard SSL / TLS Certificate Delegation

- If hosting the frontend on a provider requiring wildcard TLS verification (e.g., Vercel wildcard domain setup), add both `PLATFORM_ROOT_DOMAIN` and `*.PLATFORM_ROOT_DOMAIN` in the host's domain panel and follow its DNS-01 verification instructions (often delegating `_acme-challenge` or using provider nameservers **only after** migrating every existing record).
- Ensure HTTPS redirects preserve the exact subdomain hostname.

## Verification Checklist

1. `dig PLATFORM_ROOT_DOMAIN` returns the expected root target.
2. `dig test-slug.PLATFORM_ROOT_DOMAIN` returns `WILDCARD_CNAME_TARGET_FROM_HOST`.
3. `dig MX PLATFORM_ROOT_DOMAIN` matches the pre-change backup identically.
4. `https://PLATFORM_ROOT_DOMAIN` loads the root site.
5. `https://published-slug.PLATFORM_ROOT_DOMAIN` loads only that tenant's approved page over valid TLS.
6. `https://unknown-random.PLATFORM_ROOT_DOMAIN` renders the safe unavailable page and returns zero tenant data.
7. `https://admin.PLATFORM_ROOT_DOMAIN` is blocked from resolving as a pharmacy tenant.
