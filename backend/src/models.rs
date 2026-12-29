use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// PUBLIC ALLOWLISTED DTOs (NEVER include private evidence, quantities,
// batch numbers, expiry dates, invoice refs, Aadhaar/PAN, or internal notes)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicPharmacyPage {
    pub pharmacy_id: Uuid,
    pub website_slug: String,
    pub public_url: String,
    pub registered_firm_name: String,
    pub public_display_name: String,
    pub pharmacy_category: String,
    pub custom_category_label: Option<String>,
    pub licence_holder_name: String,
    pub licensed_premises_address: String,
    pub city_town: Option<String>,
    pub district: String,
    pub state: String,
    pub pincode: String,
    pub public_phone: Option<String>,
    pub public_email: Option<String>,
    pub opening_hours_note: Option<String>,
    pub opening_hours_note_hi: Option<String>,
    pub holiday_note: Option<String>,
    pub holiday_note_hi: Option<String>,
    pub latitude: Option<Decimal>,
    pub longitude: Option<Decimal>,
    pub pricing_disclosure_enabled: bool,
    pub last_stock_published_at: Option<DateTime<Utc>>,
    pub published_at: Option<DateTime<Utc>>,
    pub licences: Vec<PublicLicence>,
    pub pharmacists: Vec<PublicPharmacist>,
    pub inventory: Vec<PublicInventoryItem>,
    pub hospital_prices: Vec<PublicHospitalPrice>,
    pub disclaimers: PublicDisclaimers,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicLicence {
    pub licence_id: Uuid,
    pub licence_form_type: String,
    pub licence_number: String,
    pub licence_holder_name: String,
    pub issuing_authority: String,
    pub issue_date: Option<NaiveDate>,
    pub validity_type: String,
    pub valid_until: Option<NaiveDate>,
    pub renewal_status: String,
    pub verification_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicPharmacist {
    pub pharmacist_id: Uuid,
    pub full_name: String,
    pub qualification: Option<String>,
    pub state_pharmacy_council: String,
    pub registration_number: String,
    pub shift_note: Option<String>,
    /// Populated ONLY when active, un-withdrawn explicit consent exists.
    pub consented_public_photo_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicInventoryItem {
    pub inventory_id: Uuid,
    pub medicine_name: String,
    pub brand_name: Option<String>,
    pub generic_name: Option<String>,
    pub composition: Option<String>,
    pub strength: Option<String>,
    pub dosage_form: Option<String>,
    pub pack_size: Option<String>,
    pub manufacturer: Option<String>,
    pub availability_status: String,
    pub mrp_amount: Option<Decimal>,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicHospitalPrice {
    pub price_id: Uuid,
    pub manufacturer: String,
    pub brand_name: String,
    pub generic_composition: String,
    pub strength: Option<String>,
    pub pack_size: Option<String>,
    pub ptr_amount: Option<Decimal>,
    pub ptc_amount: Option<Decimal>,
    pub mrp_amount: Option<Decimal>,
    pub effective_date: NaiveDate,
    pub last_updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicDisclaimers {
    pub availability_en: String,
    pub availability_hi: String,
    pub platform_en: String,
    pub platform_hi: String,
}

// ============================================================================
// AUTH & COMMON REQUEST/RESPONSE MODELS
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub full_name: String,
    pub email: String,
    pub phone: Option<String>,
    pub password: String,
    pub preferred_lang: Option<String>,
    pub accept_terms: bool,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserSummary,
}

#[derive(Debug, Serialize)]
pub struct UserSummary {
    pub user_id: Uuid,
    pub email: String,
    pub full_name: String,
    pub roles: Vec<String>,
    pub preferred_lang: String,
}

#[derive(Debug, Deserialize)]
pub struct ContactInquiryRequest {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub organization: Option<String>,
    pub topic: Option<String>,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct CreatePharmacyRequest {
    pub registered_firm_name: String,
    pub public_display_name: String,
    pub pharmacy_category: String,
    pub custom_category_label: Option<String>,
    pub ownership_type: String,
    pub licence_holder_name: String,
    pub licensed_premises_address: String,
    pub address_line_1: Option<String>,
    pub address_line_2: Option<String>,
    pub landmark: Option<String>,
    pub city_town: Option<String>,
    pub district: String,
    pub state: Option<String>,
    pub pincode: String,
    pub public_phone: Option<String>,
    pub public_email: Option<String>,
    pub opening_hours_note: Option<String>,
    pub opening_hours_note_hi: Option<String>,
    pub holiday_note: Option<String>,
    pub holiday_note_hi: Option<String>,
    pub website_slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateLicenceRequest {
    pub licence_form_type: String,
    pub licence_number: String,
    pub licence_holder_name: String,
    pub issuing_authority: Option<String>,
    pub issue_date: Option<NaiveDate>,
    pub validity_type: Option<String>,
    pub valid_until: Option<NaiveDate>,
    pub retention_fee_due_date: Option<NaiveDate>,
    pub renewal_status: Option<String>,
    pub public_visible: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePharmacistRequest {
    pub full_name: String,
    pub qualification: Option<String>,
    pub state_pharmacy_council: Option<String>,
    pub registration_number: String,
    pub appointment_note: Option<String>,
    pub shift_note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecordConsentRequest {
    pub consent_granted: bool,
    pub consent_text_version: Option<String>,
    pub consent_text_snapshot: Option<String>,
    pub withdrawal_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertInventoryItemRequest {
    pub medicine_name: String,
    pub brand_name: Option<String>,
    pub generic_name: Option<String>,
    pub composition: Option<String>,
    pub strength: Option<String>,
    pub dosage_form: Option<String>,
    pub pack_size: Option<String>,
    pub manufacturer: Option<String>,
    pub availability_status: String,
    pub public_visible: Option<bool>,
    pub show_mrp_publicly: Option<bool>,
    pub mrp_amount: Option<Decimal>,
    pub private_quantity: Option<i32>,
    pub private_batch_number: Option<String>,
    pub private_expiry_date: Option<NaiveDate>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertHospitalPriceRequest {
    pub medicine_id: Option<Uuid>,
    pub medicine_name: String,
    pub manufacturer: String,
    pub brand_name: String,
    pub generic_composition: String,
    pub strength: Option<String>,
    pub pack_size: Option<String>,
    pub ptr_amount: Option<Decimal>,
    pub ptc_amount: Option<Decimal>,
    pub mrp_amount: Option<Decimal>,
    pub effective_date: Option<NaiveDate>,
    pub private_invoice_ref: Option<String>,
    pub private_supplier_note: Option<String>,
    pub public_visible: Option<bool>,
    pub change_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AdminDecisionRequest {
    pub decision: String, // approve, publish, reject, request_correction, suspend, restore
    pub reason: String,
    pub decision_notes_private: Option<String>,
    pub rule_version_tag: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AdminSlugChangeRequest {
    pub new_slug: String,
    pub reason: String,
    pub confirm_qr_impact: bool,
}

#[derive(Debug, Deserialize)]
pub struct AdminRuleVersionRequest {
    pub is_required: bool,
    pub publicly_visible: bool,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub source_status: String,
    pub source_note: Option<String>,
    pub config_json: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSupportCaseRequest {
    pub pharmacy_id: Option<Uuid>,
    pub subject: String,
    pub description: String,
    pub priority: Option<String>,
}
