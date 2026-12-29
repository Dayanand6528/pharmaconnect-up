# Counter QR Poster Specification

- **Encoded Payload:** Strictly the tenant's stable public URL (`https://TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN`). Zero private identifiers or patient data encoded.
- **Formats Available:**
  - `GET /api/v1/owner/pharmacies/:id/qr?format=svg` — Vector SVG for signage printers.
  - `GET /api/v1/owner/pharmacies/:id/qr?format=png` — High-resolution PNG raster.
  - `GET /api/v1/owner/pharmacies/:id/qr?format=pdf` — Print-ready A4 PDF generated in Rust (`printpdf`).
  - **Dashboard Browser Print (`window.print()`):** Full Devanagari Hindi + English A4 poster layout using Noto Sans Devanagari.
- **Mandatory Labelling:**
  - Must explicitly state: **“Information / Transparency QR — NOT a UPI / Payment QR (यह भुगतान QR नहीं है)”**.
  - Must include pharmacy display name, district, public URL in plain text, scan instructions, and last stock update date (IST).
  - Never include fake government seals or claims of government certification.
- **Scanning QA Checklist:** Test printed A4 poster on at least one budget Android camera app, Google Lens, and iOS Camera app from 30–60 cm distance under counter lighting.
