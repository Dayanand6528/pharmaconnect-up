# Regulatory Assumptions Register (Pre-Launch Verification Required)

> **Important:** The items below are **unverified product assumptions** based on a user-provided summary of a reported UP FSDA disclosure directive (referenced as effective 1 November 2026). This document is **not legal advice** and does not confirm any government order or deadline.

| Rule Code | Assumption Summary | Current Platform Default | Pre-Launch Verification Needed |
| --- | --- | --- | --- |
| `FIRM_IDENTITY` | Display registered firm name, licence-holder name, and licensed premises address publicly. | Enabled, configurable (`unverified_assumption`). | Confirm exact wording and exemptions against original UP FSDA notification. |
| `DRUG_LICENCES` | Disclose applicable drug licence numbers; keep supporting documents private. | Supports multiple licences & perpetual/retention vs. date-bound validity. | Confirm required licence forms and terminology with UP FSDA / Drug Inspector. |
| `PHARMACIST_RECORD` | Disclose registered pharmacist name and State Pharmacy Council reg. no.; photo only with explicit consent. | Enabled; photo strictly gated by withdrawable consent. | Obtain Indian privacy law review for photo consent text & retention. |
| `WEEKLY_STOCK_LIST` | Publish medicine availability list updated at least every 7 days with visible `Last Updated`. | Configurable interval (`default = 7 days`); drafts do not reset date. | Confirm legally required cadence, exemptions, and wording. |
| `HOSPITAL_PTR_PTC` | For applicable hospital/in-patient pharmacies: manufacturer, brand, generic/composition, PTR, PTC. | **Disabled** for standalone retail; **enabled** only for `hospital_inpatient`/`nursing_home`. | Confirm exact scope, effective date, invoice verification obligations. |
| `COUNTER_QR_POSTER` | Public website without login + counter-display QR code. | One stable URL QR, clearly labelled as **not a UPI/payment QR**. | Confirm display size, bilingual requirement, and placement guidance. |

## Required Pre-Launch Actions
1. Obtain and archive the original government notification from UP FSDA.
2. Confirm effective date, scope, pharmacy categories, exemptions, required fields, update frequency, licence terminology, and pricing obligations with UP FSDA or the relevant Drug Inspector.
3. Complete Indian legal and privacy review (DPDP Act readiness, consent wording, retention/deletion policy).
4. Update `compliance_rule_versions.source_status` from `unverified_assumption` to `confirmed_reference` **only after** documented legal sign-off.
