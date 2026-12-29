# Architecture & Workflow Diagrams

## System Architecture
```mermaid
flowchart TB
  V[Public visitors] --> DNS[Wildcard DNS]
  O[Pharmacy Owners / Staff] --> FE[Shared React Frontend]
  A[Platform Admins] --> FE
  DNS --> FE
  FE --> API[Rust Axum API]
  API --> TENANT[Server-side Tenant Resolver]
  TENANT --> CACHE[Tenant-Aware TTL Cache]
  TENANT --> DB[(PostgreSQL / Supabase)]
  API --> AUTH[JWT / Supabase Auth + RBAC]
  API --> STORE[Private Object Storage + Signed URLs]
  API --> JOBS[Tokio Reminder Worker]
  API --> QR[QR SVG/PNG & Poster PDF]
  DB --> RLS[Row Level Security]
```

## Tenant Hostname Routing
```mermaid
flowchart TD
  A[Request arrives with Host / X-Tenant-Host] --> B[Normalize lowercase, strip port & trailing dot]
  B --> C{Belongs to PLATFORM_ROOT_DOMAIN?}
  C -- Root/www --> R[Render platform site]
  C -- Reserved/Invalid --> X[Safe unavailable page]
  C -- Valid slug / Custom domain --> D{Active & verified in tenant_domains?}
  D -- No --> X
  D -- Yes --> E{Pharmacy status = published?}
  E -- No --> X
  E -- Yes --> F[Query allowlisted public views only]
  F --> G[Render bilingual tenant page]
```

## Onboarding & Publication Workflow
```mermaid
flowchart TD
  A[Owner registration] --> B[Firm details & category]
  B --> C[Multiple drug licences + private evidence]
  C --> D[Pharmacists & explicit photo consent]
  D --> E[Manual stock or CSV/XLSX import]
  E --> F{Pricing rule applies?}
  F -- Yes --> G[Enter invoice-backed PTR/PTC]
  F -- No --> H[Slug, preview & submit]
  G --> H
  H --> I[Admin review]
  I -- Correction --> B
  I -- Approved --> J[Publish tenant & activate domain mapping]
  J --> K[Generate stable QR & poster]
  I -- Rejected --> L[Notify owner with written reason]
```

## Safe Weekly Stock Update Workflow
```mermaid
flowchart TD
  A[Manual draft or CSV/XLSX upload] --> B[Parse & validate every row]
  B --> C{Zero errors & no duplicates?}
  C -- No --> D[Return error report; preserve prior publication]
  C -- Yes --> E[Owner reviews preview & confirms]
  E --> F[Atomic DB transaction merges inventory]
  F --> G[Create stock_snapshot & audit_logs entry]
  G --> H[Update Last Updated & next_stock_due_at]
  H --> I[Invalidate tenant cache key]
```
