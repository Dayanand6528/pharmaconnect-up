# Platform Admin & Support Guide

- **Platform Super Admin:** Full authority over application decisions (`approve`, `publish`, `reject`, `request_correction`, `suspend`, `restore`), controlled slug changes, regulatory rule versions, reserved slugs, audit logs, and support escalation.
- **Support Admin:** Scoped access to assigned support cases and only necessary tenant data. Must escalate approval, suspension, and policy decisions to a Super Admin.
- **Mandatory Written Reasons:** Every approval, rejection, correction request, suspension, restoration, or slug change requires a written reason and appends an immutable `audit_logs` record.
- **Slug Changes:** Require explicit confirmation of QR/printed-poster URL impact. Changing a slug retires the previous subdomain mapping and increments the QR version.
- **Label Discipline:** Always describe reviews as **“Platform reviewed”** — never “Government Verified”, “UP FSDA Approved”, or “Legally Compliant”.
