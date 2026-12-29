use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    audit::record_audit,
    auth::{authenticate_request, require_pharmacy_access},
    error::{ApiError, ApiResult, ValidationIssue},
    models::{
        CreateLicenceRequest, CreatePharmacistRequest, CreatePharmacyRequest,
        CreateSupportCaseRequest, RecordConsentRequest, UpsertHospitalPriceRequest,
        UpsertInventoryItemRequest,
    },
    qr::{generate_counter_poster_pdf, generate_qr_png, generate_qr_svg},
    storage::{generate_signed_token, read_private_file, save_private_upload, verify_signed_token},
    tenant::check_slug_availability,
    validation::{
        is_non_negative_decimal, is_valid_email, is_valid_pincode, normalize_availability,
        validate_non_empty, ALLOWED_CATEGORIES,
    },
    AppState,
};

pub async fn list_my_pharmacies(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;

    let rows = sqlx::query(
        r#"
        SELECT DISTINCT p.pharmacy_id, p.registered_firm_name, p.public_display_name,
               p.pharmacy_category, p.district, p.state, p.pincode, p.website_slug,
               p.publication_status, p.pricing_disclosure_enabled,
               p.last_stock_published_at, p.next_stock_due_at, p.stock_update_interval_days,
               p.published_at, p.updated_at
        FROM pharmacies p
        LEFT JOIN pharmacy_members pm ON pm.pharmacy_id = p.pharmacy_id AND pm.user_id = $1 AND pm.is_active = TRUE
        WHERE p.owner_user_id = $1 OR pm.user_id = $1
        ORDER BY p.created_at DESC
        "#,
    )
    .bind(user.user_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let slug: Option<String> = r.get("website_slug");
            json!({
                "pharmacy_id": r.get::<Uuid, _>("pharmacy_id"),
                "registered_firm_name": r.get::<String, _>("registered_firm_name"),
                "public_display_name": r.get::<String, _>("public_display_name"),
                "pharmacy_category": r.get::<String, _>("pharmacy_category"),
                "district": r.get::<String, _>("district"),
                "state": r.get::<String, _>("state"),
                "pincode": r.get::<String, _>("pincode"),
                "website_slug": slug,
                "public_url": slug.as_deref().map(|s| state.config.tenant_public_url(s)),
                "publication_status": r.get::<String, _>("publication_status"),
                "pricing_disclosure_enabled": r.get::<bool, _>("pricing_disclosure_enabled"),
                "last_stock_published_at": r.get::<Option<DateTime<Utc>>, _>("last_stock_published_at"),
                "next_stock_due_at": r.get::<Option<DateTime<Utc>>, _>("next_stock_due_at"),
                "stock_update_interval_days": r.get::<i32, _>("stock_update_interval_days"),
                "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at"),
                "updated_at": r.get::<DateTime<Utc>, _>("updated_at")
            })
        })
        .collect();

    Ok(Json(json!({ "items": items })))
}

pub async fn create_pharmacy(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreatePharmacyRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;

    let mut issues = Vec::new();
    validate_non_empty(&mut issues, "registered_firm_name", &req.registered_firm_name, 3, 160);
    validate_non_empty(&mut issues, "public_display_name", &req.public_display_name, 3, 120);
    validate_non_empty(&mut issues, "licence_holder_name", &req.licence_holder_name, 2, 120);
    validate_non_empty(&mut issues, "licensed_premises_address", &req.licensed_premises_address, 8, 400);
    validate_non_empty(&mut issues, "district", &req.district, 2, 80);
    if !ALLOWED_CATEGORIES.contains(&req.pharmacy_category.as_str()) {
        issues.push(ValidationIssue {
            field: "pharmacy_category".to_string(),
            message: "Unsupported pharmacy category.".to_string(),
        });
    }
    if !is_valid_pincode(&req.pincode) {
        issues.push(ValidationIssue {
            field: "pincode".to_string(),
            message: "Enter a valid 6-digit Indian PIN code.".to_string(),
        });
    }
    if let Some(ref em) = req.public_email.as_deref().filter(|s| !s.trim().is_empty()) {
        if !is_valid_email(em) {
            issues.push(ValidationIssue {
                field: "public_email".to_string(),
                message: "Enter a valid public email address.".to_string(),
            });
        }
    }

    let slug_clean = req
        .website_slug
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());
    if let Some(ref s) = slug_clean {
        let (ok, reason) = check_slug_availability(&state.pool, s).await?;
        if !ok {
            issues.push(ValidationIssue {
                field: "website_slug".to_string(),
                message: reason.unwrap_or_else(|| "Slug unavailable.".to_string()),
            });
        }
    }

    if !issues.is_empty() {
        return Err(ApiError::Validation(issues));
    }

    // Conditional pricing enabled ONLY for hospital/in-patient categories by default
    let pricing_enabled = matches!(req.pharmacy_category.as_str(), "hospital_inpatient" | "nursing_home");

    let pharmacy_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO pharmacies (
            owner_user_id, registered_firm_name, public_display_name, pharmacy_category,
            custom_category_label, ownership_type, licence_holder_name, licensed_premises_address,
            address_line_1, address_line_2, landmark, city_town, district, state, pincode,
            public_phone, public_email, opening_hours_note, opening_hours_note_hi,
            holiday_note, holiday_note_hi, website_slug, stock_update_interval_days,
            pricing_disclosure_enabled, publication_status
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8,
            $9, $10, $11, $12, $13, $14, $15,
            $16, $17, $18, $19, $20, $21, $22, $23, $24, 'draft'
        )
        RETURNING pharmacy_id
        "#,
    )
    .bind(user.user_id)
    .bind(req.registered_firm_name.trim())
    .bind(req.public_display_name.trim())
    .bind(&req.pharmacy_category)
    .bind(req.custom_category_label.as_deref().map(str::trim))
    .bind(&req.ownership_type)
    .bind(req.licence_holder_name.trim())
    .bind(req.licensed_premises_address.trim())
    .bind(req.address_line_1.as_deref().map(str::trim))
    .bind(req.address_line_2.as_deref().map(str::trim))
    .bind(req.landmark.as_deref().map(str::trim))
    .bind(req.city_town.as_deref().map(str::trim))
    .bind(req.district.trim())
    .bind(req.state.as_deref().unwrap_or("Uttar Pradesh"))
    .bind(&req.pincode)
    .bind(req.public_phone.as_deref().map(str::trim))
    .bind(req.public_email.as_deref().map(str::trim))
    .bind(req.opening_hours_note.as_deref().map(str::trim))
    .bind(req.opening_hours_note_hi.as_deref().map(str::trim))
    .bind(req.holiday_note.as_deref().map(str::trim))
    .bind(req.holiday_note_hi.as_deref().map(str::trim))
    .bind(&slug_clean)
    .bind(state.config.default_stock_interval_days as i32)
    .bind(pricing_enabled)
    .fetch_one(&state.pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO pharmacy_members
            (pharmacy_id, user_id, member_role, can_edit_profile, can_manage_stock, can_import_stock, can_manage_pricing, can_manage_staff)
        VALUES ($1, $2, 'owner', TRUE, TRUE, TRUE, TRUE, TRUE)
        ON CONFLICT (pharmacy_id, user_id) DO NOTHING
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .execute(&state.pool)
    .await?;

    if let Some(ref s) = slug_clean {
        let host = format!("{}.{}", s, state.config.platform_root_domain.to_lowercase());
        sqlx::query(
            r#"
            INSERT INTO tenant_domains (pharmacy_id, hostname, domain_type, slug, verification_status, domain_status, is_primary)
            VALUES ($1, $2, 'subdomain', $3, 'pending', 'inactive', TRUE)
            ON CONFLICT (hostname) DO NOTHING
            "#,
        )
        .bind(pharmacy_id)
        .bind(&host)
        .bind(s)
        .execute(&state.pool)
        .await?;
    }

    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        "pharmacy.create_draft",
        "pharmacy",
        Some(&pharmacy_id.to_string()),
        None,
        Some(json!({ "slug": slug_clean, "category": req.pharmacy_category })),
        None,
    )
    .await;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "pharmacy_id": pharmacy_id,
            "publication_status": "draft",
            "pricing_disclosure_enabled": pricing_enabled
        })),
    ))
}

pub async fn get_pharmacy_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let _perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;

    let p = sqlx::query(
        r#"
        SELECT pharmacy_id, registered_firm_name, public_display_name, pharmacy_category,
               custom_category_label, ownership_type, licence_holder_name, licensed_premises_address,
               city_town, district, state, pincode, public_phone, public_email,
               opening_hours_note, opening_hours_note_hi, holiday_note, holiday_note_hi,
               website_slug, publication_status, stock_update_interval_days,
               last_stock_published_at, next_stock_due_at, pricing_disclosure_enabled,
               owner_declaration_accepted, suspension_reason, published_at, updated_at
        FROM pharmacies WHERE pharmacy_id = $1 LIMIT 1
        "#,
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let licences = sqlx::query(
        r#"
        SELECT licence_id, licence_form_type, licence_number, licence_holder_name,
               issuing_authority, issue_date, validity_type, valid_until, retention_fee_due_date,
               renewal_status, private_evidence_path, private_evidence_name, public_visible,
               verification_status, reviewed_at, created_at
        FROM drug_licenses WHERE pharmacy_id = $1 ORDER BY created_at DESC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "licence_id": r.get::<Uuid, _>("licence_id"),
            "licence_form_type": r.get::<String, _>("licence_form_type"),
            "licence_number": r.get::<String, _>("licence_number"),
            "licence_holder_name": r.get::<String, _>("licence_holder_name"),
            "issuing_authority": r.get::<String, _>("issuing_authority"),
            "issue_date": r.get::<Option<NaiveDate>, _>("issue_date"),
            "validity_type": r.get::<String, _>("validity_type"),
            "valid_until": r.get::<Option<NaiveDate>, _>("valid_until"),
            "retention_fee_due_date": r.get::<Option<NaiveDate>, _>("retention_fee_due_date"),
            "renewal_status": r.get::<String, _>("renewal_status"),
            "has_evidence": r.get::<Option<String>, _>("private_evidence_path").is_some(),
            "private_evidence_name": r.get::<Option<String>, _>("private_evidence_name"),
            "public_visible": r.get::<bool, _>("public_visible"),
            "verification_status": r.get::<String, _>("verification_status"),
            "reviewed_at": r.get::<Option<DateTime<Utc>>, _>("reviewed_at")
        })
    })
    .collect::<Vec<_>>();

    let pharmacists = sqlx::query(
        r#"
        SELECT ph.pharmacist_id, ph.full_name, ph.qualification, ph.state_pharmacy_council,
               ph.registration_number, ph.appointment_note, ph.shift_note, ph.is_active,
               ph.verification_status, ph.publication_status,
               ph.private_cert_path IS NOT NULL AS has_cert,
               ph.public_photo_path IS NOT NULL AS has_public_photo,
               (SELECT pc.consent_granted FROM pharmacist_consents pc WHERE pc.pharmacist_id = ph.pharmacist_id ORDER BY pc.created_at DESC LIMIT 1) AS latest_consent_granted,
               (SELECT pc.withdrawn_at FROM pharmacist_consents pc WHERE pc.pharmacist_id = ph.pharmacist_id ORDER BY pc.created_at DESC LIMIT 1) AS latest_withdrawn_at,
               (SELECT pc.consent_text_version FROM pharmacist_consents pc WHERE pc.pharmacist_id = ph.pharmacist_id ORDER BY pc.created_at DESC LIMIT 1) AS latest_consent_version
        FROM pharmacists ph
        WHERE ph.pharmacy_id = $1
        ORDER BY ph.created_at DESC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "pharmacist_id": r.get::<Uuid, _>("pharmacist_id"),
            "full_name": r.get::<String, _>("full_name"),
            "qualification": r.get::<Option<String>, _>("qualification"),
            "state_pharmacy_council": r.get::<String, _>("state_pharmacy_council"),
            "registration_number": r.get::<String, _>("registration_number"),
            "appointment_note": r.get::<Option<String>, _>("appointment_note"),
            "shift_note": r.get::<Option<String>, _>("shift_note"),
            "is_active": r.get::<bool, _>("is_active"),
            "verification_status": r.get::<String, _>("verification_status"),
            "publication_status": r.get::<String, _>("publication_status"),
            "has_cert": r.get::<bool, _>("has_cert"),
            "has_public_photo": r.get::<bool, _>("has_public_photo"),
            "photo_consent_active": r.get::<Option<bool>, _>("latest_consent_granted") == Some(true)
                && r.get::<Option<DateTime<Utc>>, _>("latest_withdrawn_at").is_none(),
            "consent_version": r.get::<Option<String>, _>("latest_consent_version")
        })
    })
    .collect::<Vec<_>>();

    let inventory = sqlx::query(
        r#"
        SELECT pi.inventory_id, pi.medicine_id, m.medicine_name, m.brand_name, m.generic_name,
               m.composition, m.strength, m.dosage_form, m.pack_size, m.manufacturer,
               pi.availability_status, pi.public_visible, pi.show_mrp_publicly,
               pi.mrp_amount, pi.private_quantity, pi.private_batch_number, pi.private_expiry_date,
               pi.last_verified_at, pi.published_at
        FROM pharmacy_inventory pi
        JOIN medicines m ON m.medicine_id = pi.medicine_id
        WHERE pi.pharmacy_id = $1
        ORDER BY m.medicine_name ASC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "inventory_id": r.get::<Uuid, _>("inventory_id"),
            "medicine_id": r.get::<Uuid, _>("medicine_id"),
            "medicine_name": r.get::<String, _>("medicine_name"),
            "brand_name": r.get::<Option<String>, _>("brand_name"),
            "generic_name": r.get::<Option<String>, _>("generic_name"),
            "composition": r.get::<Option<String>, _>("composition"),
            "strength": r.get::<Option<String>, _>("strength"),
            "dosage_form": r.get::<Option<String>, _>("dosage_form"),
            "pack_size": r.get::<Option<String>, _>("pack_size"),
            "manufacturer": r.get::<Option<String>, _>("manufacturer"),
            "availability_status": r.get::<String, _>("availability_status"),
            "public_visible": r.get::<bool, _>("public_visible"),
            "show_mrp_publicly": r.get::<bool, _>("show_mrp_publicly"),
            "mrp_amount": r.get::<Option<Decimal>, _>("mrp_amount"),
            "private_quantity": r.get::<Option<i32>, _>("private_quantity"),
            "private_batch_number": r.get::<Option<String>, _>("private_batch_number"),
            "private_expiry_date": r.get::<Option<NaiveDate>, _>("private_expiry_date"),
            "last_verified_at": r.get::<Option<DateTime<Utc>>, _>("last_verified_at"),
            "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at")
        })
    })
    .collect::<Vec<_>>();

    let prices = sqlx::query(
        r#"
        SELECT price_id, medicine_id, manufacturer, brand_name, generic_composition,
               strength, pack_size, ptr_amount, ptc_amount, mrp_amount,
               effective_date, private_invoice_ref, verification_status, public_visible, last_updated_at
        FROM hospital_medicine_prices WHERE pharmacy_id = $1 ORDER BY brand_name ASC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "price_id": r.get::<Uuid, _>("price_id"),
            "medicine_id": r.get::<Uuid, _>("medicine_id"),
            "manufacturer": r.get::<String, _>("manufacturer"),
            "brand_name": r.get::<String, _>("brand_name"),
            "generic_composition": r.get::<String, _>("generic_composition"),
            "strength": r.get::<Option<String>, _>("strength"),
            "pack_size": r.get::<Option<String>, _>("pack_size"),
            "ptr_amount": r.get::<Option<Decimal>, _>("ptr_amount"),
            "ptc_amount": r.get::<Option<Decimal>, _>("ptc_amount"),
            "mrp_amount": r.get::<Option<Decimal>, _>("mrp_amount"),
            "effective_date": r.get::<NaiveDate, _>("effective_date"),
            "private_invoice_ref": r.get::<Option<String>, _>("private_invoice_ref"),
            "verification_status": r.get::<String, _>("verification_status"),
            "public_visible": r.get::<bool, _>("public_visible"),
            "last_updated_at": r.get::<DateTime<Utc>, _>("last_updated_at")
        })
    })
    .collect::<Vec<_>>();

    let slug: Option<String> = p.get("website_slug");
    Ok(Json(json!({
        "profile": {
            "pharmacy_id": p.get::<Uuid, _>("pharmacy_id"),
            "registered_firm_name": p.get::<String, _>("registered_firm_name"),
            "public_display_name": p.get::<String, _>("public_display_name"),
            "pharmacy_category": p.get::<String, _>("pharmacy_category"),
            "custom_category_label": p.get::<Option<String>, _>("custom_category_label"),
            "ownership_type": p.get::<String, _>("ownership_type"),
            "licence_holder_name": p.get::<String, _>("licence_holder_name"),
            "licensed_premises_address": p.get::<String, _>("licensed_premises_address"),
            "city_town": p.get::<Option<String>, _>("city_town"),
            "district": p.get::<String, _>("district"),
            "state": p.get::<String, _>("state"),
            "pincode": p.get::<String, _>("pincode"),
            "public_phone": p.get::<Option<String>, _>("public_phone"),
            "public_email": p.get::<Option<String>, _>("public_email"),
            "opening_hours_note": p.get::<Option<String>, _>("opening_hours_note"),
            "opening_hours_note_hi": p.get::<Option<String>, _>("opening_hours_note_hi"),
            "holiday_note": p.get::<Option<String>, _>("holiday_note"),
            "holiday_note_hi": p.get::<Option<String>, _>("holiday_note_hi"),
            "website_slug": slug,
            "public_url": slug.as_deref().map(|s| state.config.tenant_public_url(s)),
            "publication_status": p.get::<String, _>("publication_status"),
            "stock_update_interval_days": p.get::<i32, _>("stock_update_interval_days"),
            "last_stock_published_at": p.get::<Option<DateTime<Utc>>, _>("last_stock_published_at"),
            "next_stock_due_at": p.get::<Option<DateTime<Utc>>, _>("next_stock_due_at"),
            "pricing_disclosure_enabled": p.get::<bool, _>("pricing_disclosure_enabled"),
            "owner_declaration_accepted": p.get::<bool, _>("owner_declaration_accepted"),
            "suspension_reason": p.get::<Option<String>, _>("suspension_reason"),
            "published_at": p.get::<Option<DateTime<Utc>>, _>("published_at"),
            "updated_at": p.get::<DateTime<Utc>, _>("updated_at")
        },
        "licences": licences,
        "pharmacists": pharmacists,
        "inventory": inventory,
        "hospital_prices": prices
    })))
}

pub async fn add_licence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<CreateLicenceRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_edit_profile && !perms.is_owner {
        return Err(ApiError::Forbidden("Profile edit permission required.".to_string()));
    }
    if req.licence_number.trim().len() < 3 || req.licence_form_type.trim().len() < 2 {
        return Err(ApiError::BadRequest("Licence form type and licence number are required.".to_string()));
    }

    let licence_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO drug_licenses (
            pharmacy_id, licence_form_type, licence_number, licence_holder_name,
            issuing_authority, issue_date, validity_type, valid_until,
            retention_fee_due_date, renewal_status, public_visible
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING licence_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(req.licence_form_type.trim())
    .bind(req.licence_number.trim())
    .bind(req.licence_holder_name.trim())
    .bind(req.issuing_authority.as_deref().unwrap_or("UP FSDA / State Licensing Authority"))
    .bind(req.issue_date)
    .bind(req.validity_type.as_deref().unwrap_or("date_bound"))
    .bind(req.valid_until)
    .bind(req.retention_fee_due_date)
    .bind(req.renewal_status.as_deref().unwrap_or("active"))
    .bind(req.public_visible.unwrap_or(true))
    .fetch_one(&state.pool)
    .await?;

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        "licence.create",
        "drug_license",
        Some(&licence_id.to_string()),
        None,
        Some(json!({ "form": req.licence_form_type, "number": req.licence_number })),
        None,
    )
    .await;

    Ok((StatusCode::CREATED, Json(json!({ "licence_id": licence_id }))))
}

pub async fn upload_licence_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((pharmacy_id, licence_id)): Path<(Uuid, Uuid)>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_edit_profile && !perms.is_owner {
        return Err(ApiError::Forbidden("Profile edit permission required.".to_string()));
    }

    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT licence_id FROM drug_licenses WHERE licence_id = $1 AND pharmacy_id = $2",
    )
    .bind(licence_id)
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?;
    if exists.is_none() {
        return Err(ApiError::NotFound("Licence record not found.".to_string()));
    }

    let mut fname = String::new();
    let mut bytes = Vec::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Multipart error: {}", e)))?
    {
        if field.name() == Some("file") {
            fname = field.file_name().unwrap_or("evidence.pdf").to_string();
            bytes = field
                .bytes()
                .await
                .map_err(|e| ApiError::BadRequest(format!("Read error: {}", e)))?
                .to_vec();
            break;
        }
    }

    let key = save_private_upload(&state.config, pharmacy_id, "licences", &fname, &bytes).await?;
    sqlx::query(
        "UPDATE drug_licenses SET private_evidence_path = $1, private_evidence_name = $2, updated_at = NOW() WHERE licence_id = $3 AND pharmacy_id = $4",
    )
    .bind(&key)
    .bind(&fname)
    .bind(licence_id)
    .bind(pharmacy_id)
    .execute(&state.pool)
    .await?;

    let (sig, exp) = generate_signed_token(
        &key,
        state.config.active_jwt_secret(),
        state.config.signed_url_ttl_seconds,
    );
    Ok(Json(json!({
        "uploaded": true,
        "file_name": fname,
        "signed_download_path": format!("/api/v1/private-files?key={}&exp={}&sig={}", url::form_urlencoded::byte_serialize(key.as_bytes()).collect::<String>(), exp, sig)
    })))
}

#[derive(Debug, Deserialize)]
pub struct SignedFileQuery {
    pub key: String,
    pub exp: i64,
    pub sig: String,
}

/// Serves a private file ONLY with a valid, unexpired HMAC signature generated server-side.
pub async fn download_signed_private_file(
    State(state): State<AppState>,
    Query(q): Query<SignedFileQuery>,
) -> ApiResult<impl IntoResponse> {
    if !verify_signed_token(&q.key, q.exp, &q.sig, state.config.active_jwt_secret()) {
        return Err(ApiError::Forbidden("Signed URL is invalid or expired.".to_string()));
    }
    let bytes = read_private_file(&state.config, &q.key).await?;
    let content_type = if q.key.ends_with(".pdf") {
        "application/pdf"
    } else if q.key.ends_with(".png") {
        "image/png"
    } else if q.key.ends_with(".webp") {
        "image/webp"
    } else {
        "image/jpeg"
    };
    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    Ok((StatusCode::OK, h, bytes))
}

pub async fn add_pharmacist(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<CreatePharmacistRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_edit_profile && !perms.is_owner {
        return Err(ApiError::Forbidden("Profile edit permission required.".to_string()));
    }
    if req.full_name.trim().len() < 2 || req.registration_number.trim().len() < 2 {
        return Err(ApiError::BadRequest("Pharmacist name and registration number are required.".to_string()));
    }

    let pharmacist_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO pharmacists
            (pharmacy_id, full_name, qualification, state_pharmacy_council, registration_number, appointment_note, shift_note, publication_status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'draft')
        RETURNING pharmacist_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(req.full_name.trim())
    .bind(req.qualification.as_deref().map(str::trim))
    .bind(req.state_pharmacy_council.as_deref().unwrap_or("Uttar Pradesh State Pharmacy Council"))
    .bind(req.registration_number.trim())
    .bind(req.appointment_note.as_deref().map(str::trim))
    .bind(req.shift_note.as_deref().map(str::trim))
    .fetch_one(&state.pool)
    .await?;

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    Ok((StatusCode::CREATED, Json(json!({ "pharmacist_id": pharmacist_id }))))
}

/// Records explicit photo consent or withdraws it.
/// Withdrawal IMMEDIATELY clears public_photo_path and invalidates tenant cache!
pub async fn record_pharmacist_consent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((pharmacy_id, pharmacist_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<RecordConsentRequest>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_edit_profile && !perms.is_owner {
        return Err(ApiError::Forbidden("Profile edit permission required.".to_string()));
    }

    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT pharmacist_id FROM pharmacists WHERE pharmacist_id = $1 AND pharmacy_id = $2",
    )
    .bind(pharmacist_id)
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?;
    if exists.is_none() {
        return Err(ApiError::NotFound("Pharmacist record not found.".to_string()));
    }

    let now = Utc::now();
    let version = req.consent_text_version.as_deref().unwrap_or("v1.0");
    let snapshot = req.consent_text_snapshot.as_deref().unwrap_or(
        if req.consent_granted {
            "I explicitly consent to display my approved photograph publicly alongside my name and registration number."
        } else {
            "Public photograph consent withdrawn or not granted; photograph must not be displayed publicly."
        },
    );

    let consent_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO pharmacist_consents (
            pharmacy_id, pharmacist_id, consent_type, consent_granted,
            consent_text_version, consent_text_snapshot, recorded_by,
            consented_at, withdrawn_at, withdrawal_reason
        ) VALUES ($1, $2, 'public_photo_display', $3, $4, $5, $6, $7, $8, $9)
        RETURNING consent_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(pharmacist_id)
    .bind(req.consent_granted)
    .bind(version)
    .bind(snapshot)
    .bind(user.user_id)
    .bind(if req.consent_granted { Some(now) } else { None })
    .bind(if req.consent_granted { None } else { Some(now) })
    .bind(req.withdrawal_reason.as_deref().map(str::trim))
    .fetch_one(&state.pool)
    .await?;

    // If consent withdrawn or denied, immediately remove public photo reference!
    if !req.consent_granted {
        sqlx::query(
            "UPDATE pharmacists SET public_photo_path = NULL, updated_at = NOW() WHERE pharmacist_id = $1 AND pharmacy_id = $2",
        )
        .bind(pharmacist_id)
        .bind(pharmacy_id)
        .execute(&state.pool)
        .await?;
    }

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        if req.consent_granted { "pharmacist.consent_granted" } else { "pharmacist.consent_withdrawn" },
        "pharmacist",
        Some(&pharmacist_id.to_string()),
        None,
        Some(json!({ "consent_id": consent_id, "version": version })),
        req.withdrawal_reason.as_deref(),
    )
    .await;

    Ok(Json(json!({
        "consent_id": consent_id,
        "consent_granted": req.consent_granted,
        "public_photo_removed": !req.consent_granted
    })))
}

pub async fn upsert_inventory_item(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<UpsertInventoryItemRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_manage_stock {
        return Err(ApiError::Forbidden("Stock edit permission required.".to_string()));
    }
    if req.medicine_name.trim().len() < 2 {
        return Err(ApiError::BadRequest("Medicine name is required.".to_string()));
    }
    let avail = normalize_availability(&req.availability_status).map_err(ApiError::BadRequest)?;
    if !is_non_negative_decimal(req.mrp_amount) {
        return Err(ApiError::BadRequest("MRP must be non-negative.".to_string()));
    }
    if req.private_quantity.is_some_and(|q| q < 0) {
        return Err(ApiError::BadRequest("Quantity cannot be negative.".to_string()));
    }

    let existing_med: Option<Uuid> = sqlx::query_scalar(
        r#"
        SELECT medicine_id FROM medicines
        WHERE lower(medicine_name) = lower($1) AND (pharmacy_id = $2 OR pharmacy_id IS NULL)
        ORDER BY CASE WHEN pharmacy_id = $2 THEN 0 ELSE 1 END LIMIT 1
        "#,
    )
    .bind(req.medicine_name.trim())
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?;

    let medicine_id = match existing_med {
        Some(id) => id,
        None => {
            sqlx::query_scalar(
                r#"
                INSERT INTO medicines (pharmacy_id, medicine_name, brand_name, generic_name, composition, strength, dosage_form, pack_size, manufacturer)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                RETURNING medicine_id
                "#,
            )
            .bind(pharmacy_id)
            .bind(req.medicine_name.trim())
            .bind(req.brand_name.as_deref().map(str::trim))
            .bind(req.generic_name.as_deref().map(str::trim))
            .bind(req.composition.as_deref().map(str::trim))
            .bind(req.strength.as_deref().map(str::trim))
            .bind(req.dosage_form.as_deref().map(str::trim))
            .bind(req.pack_size.as_deref().map(str::trim))
            .bind(req.manufacturer.as_deref().map(str::trim))
            .fetch_one(&state.pool)
            .await?
        }
    };

    // NOTE: Saving an individual item is a draft/edit — it does NOT reset `last_stock_published_at` or `next_stock_due_at`.
    let inventory_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO pharmacy_inventory (
            pharmacy_id, medicine_id, availability_status, public_visible, show_mrp_publicly,
            mrp_amount, private_quantity, private_batch_number, private_expiry_date, last_verified_at, last_verified_by, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW(), $10, NOW())
        ON CONFLICT (pharmacy_id, medicine_id) DO UPDATE SET
            availability_status = EXCLUDED.availability_status,
            public_visible = EXCLUDED.public_visible,
            show_mrp_publicly = EXCLUDED.show_mrp_publicly,
            mrp_amount = EXCLUDED.mrp_amount,
            private_quantity = EXCLUDED.private_quantity,
            private_batch_number = EXCLUDED.private_batch_number,
            private_expiry_date = EXCLUDED.private_expiry_date,
            last_verified_at = NOW(),
            last_verified_by = EXCLUDED.last_verified_by,
            updated_at = NOW()
        RETURNING inventory_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(medicine_id)
    .bind(&avail)
    .bind(req.public_visible.unwrap_or(true))
    .bind(req.show_mrp_publicly.unwrap_or(false))
    .bind(req.mrp_amount)
    .bind(req.private_quantity)
    .bind(req.private_batch_number.as_deref().map(str::trim))
    .bind(req.private_expiry_date)
    .bind(user.user_id)
    .fetch_one(&state.pool)
    .await?;

    sqlx::query(
        "INSERT INTO stock_update_logs (pharmacy_id, actor_user_id, action_type, items_affected, summary_note) VALUES ($1, $2, 'draft_save', 1, $3)",
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(format!("Draft updated for '{}'", req.medicine_name.trim()))
    .execute(&state.pool)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "inventory_id": inventory_id,
            "medicine_id": medicine_id,
            "note": "Draft saved. Publish stock list to update the public Last Updated date."
        })),
    ))
}

/// Explicitly publishes the pharmacy's stock list: updates Last Updated, next due date, snapshot, and cache.
pub async fn publish_stock_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_manage_stock {
        return Err(ApiError::Forbidden("Stock publish permission required.".to_string()));
    }

    let items = sqlx::query(
        r#"
        SELECT pi.inventory_id, m.medicine_name, pi.availability_status
        FROM pharmacy_inventory pi
        JOIN medicines m ON m.medicine_id = pi.medicine_id
        WHERE pi.pharmacy_id = $1 AND pi.public_visible = TRUE AND pi.availability_status <> 'not_published'
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?;

    if items.is_empty() {
        return Err(ApiError::BadRequest(
            "Add at least one publicly visible medicine before publishing the stock list.".to_string(),
        ));
    }

    let interval_days: i32 = sqlx::query_scalar(
        "SELECT stock_update_interval_days FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let now = Utc::now();
    let next_due = now + Duration::days(interval_days.max(1) as i64);
    let mut in_stock = 0i32;
    let mut out_of_stock = 0i32;
    let snapshot_arr: Vec<Value> = items
        .iter()
        .map(|r| {
            let st: String = r.get("availability_status");
            if st == "in_stock" {
                in_stock += 1;
            } else if st == "out_of_stock" {
                out_of_stock += 1;
            }
            json!({
                "medicine_name": r.get::<String, _>("medicine_name"),
                "availability_status": st
            })
        })
        .collect();

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "UPDATE pharmacy_inventory SET published_at = $1 WHERE pharmacy_id = $2 AND public_visible = TRUE",
    )
    .bind(now)
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE pharmacies SET last_stock_published_at = $1, next_stock_due_at = $2, updated_at = $1 WHERE pharmacy_id = $3",
    )
    .bind(now)
    .bind(next_due)
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO stock_snapshots
            (pharmacy_id, published_by, published_at, next_due_at, item_count, in_stock_count, out_of_stock_count, snapshot_data)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(now)
    .bind(next_due)
    .bind(items.len() as i32)
    .bind(in_stock)
    .bind(out_of_stock)
    .bind(json!(snapshot_arr))
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO stock_update_logs (pharmacy_id, actor_user_id, action_type, items_affected, summary_note, published_at, next_due_at)
        VALUES ($1, $2, 'manual_publish', $3, 'Owner published medicine availability list.', $4, $5)
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(items.len() as i32)
    .bind(now)
    .bind(next_due)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    state.cache.invalidate_pharmacy(pharmacy_id).await;

    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        "stock.manual_publish",
        "pharmacy",
        Some(&pharmacy_id.to_string()),
        None,
        Some(json!({ "item_count": items.len(), "next_due_at": next_due })),
        None,
    )
    .await;

    Ok(Json(json!({
        "published": true,
        "item_count": items.len(),
        "last_stock_published_at": now,
        "next_stock_due_at": next_due
    })))
}

/// Conditional hospital/in-patient pricing CRUD. Never infers or fabricates PTR/PTC.
pub async fn upsert_hospital_price(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<UpsertHospitalPriceRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_manage_pricing {
        return Err(ApiError::Forbidden("Pricing edit permission required.".to_string()));
    }

    let enabled: bool = sqlx::query_scalar(
        "SELECT pricing_disclosure_enabled FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;
    if !enabled {
        return Err(ApiError::Forbidden(
            "Conditional PTR/PTC pricing disclosure is not enabled for this pharmacy category.".to_string(),
        ));
    }

    if !is_non_negative_decimal(req.ptr_amount)
        || !is_non_negative_decimal(req.ptc_amount)
        || !is_non_negative_decimal(req.mrp_amount)
    {
        return Err(ApiError::BadRequest("PTR, PTC, and MRP must be non-negative numeric values.".to_string()));
    }

    let medicine_id = match req.medicine_id {
        Some(id) => id,
        None => {
            sqlx::query_scalar(
                r#"
                INSERT INTO medicines (pharmacy_id, medicine_name, brand_name, generic_name, strength, pack_size, manufacturer)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING medicine_id
                "#,
            )
            .bind(pharmacy_id)
            .bind(req.medicine_name.trim())
            .bind(req.brand_name.trim())
            .bind(req.generic_composition.trim())
            .bind(req.strength.as_deref().map(str::trim))
            .bind(req.pack_size.as_deref().map(str::trim))
            .bind(req.manufacturer.trim())
            .fetch_one(&state.pool)
            .await?
        }
    };

    let eff = req.effective_date.unwrap_or_else(|| Utc::now().date_naive());
    let price_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO hospital_medicine_prices (
            pharmacy_id, medicine_id, manufacturer, brand_name, generic_composition,
            strength, pack_size, ptr_amount, ptc_amount, mrp_amount, effective_date,
            private_invoice_ref, private_supplier_note, public_visible, updated_by, last_updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, NOW())
        RETURNING price_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(medicine_id)
    .bind(req.manufacturer.trim())
    .bind(req.brand_name.trim())
    .bind(req.generic_composition.trim())
    .bind(req.strength.as_deref().map(str::trim))
    .bind(req.pack_size.as_deref().map(str::trim))
    .bind(req.ptr_amount)
    .bind(req.ptc_amount)
    .bind(req.mrp_amount)
    .bind(eff)
    .bind(req.private_invoice_ref.as_deref().map(str::trim))
    .bind(req.private_supplier_note.as_deref().map(str::trim))
    .bind(req.public_visible.unwrap_or(false))
    .bind(user.user_id)
    .fetch_one(&state.pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO price_history (pharmacy_id, price_id, new_ptr, new_ptc, new_mrp, effective_date, changed_by, change_reason)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(pharmacy_id)
    .bind(price_id)
    .bind(req.ptr_amount)
    .bind(req.ptc_amount)
    .bind(req.mrp_amount)
    .bind(eff)
    .bind(user.user_id)
    .bind(req.change_reason.as_deref().unwrap_or("Initial verified entry"))
    .execute(&state.pool)
    .await?;

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    Ok((StatusCode::CREATED, Json(json!({ "price_id": price_id }))))
}

/// Validates completeness and submits pharmacy onboarding application for admin review.
pub async fn submit_for_review(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.is_owner && !user.is_super_admin() {
        return Err(ApiError::Forbidden("Only the pharmacy owner may submit for review.".to_string()));
    }

    let accepted = body
        .get("owner_declaration_accepted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !accepted {
        return Err(ApiError::BadRequest(
            "Owner declaration must be accepted before submission.".to_string(),
        ));
    }

    let slug: Option<String> = sqlx::query_scalar(
        "SELECT website_slug FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;
    let licence_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM drug_licenses WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;
    let pharmacist_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pharmacists WHERE pharmacy_id = $1 AND is_active = TRUE",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;
    let stock_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pharmacy_inventory WHERE pharmacy_id = $1 AND public_visible = TRUE",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let mut missing = Vec::new();
    if slug.as_deref().is_none_or(str::is_empty) {
        missing.push("website_slug");
    }
    if licence_count == 0 {
        missing.push("drug_licence");
    }
    if pharmacist_count == 0 {
        missing.push("pharmacist_record");
    }
    if stock_count == 0 {
        missing.push("medicine_stock_list");
    }

    if !missing.is_empty() {
        return Err(ApiError::BadRequest(format!(
            "Cannot submit incomplete draft. Missing: {}",
            missing.join(", ")
        )));
    }

    sqlx::query(
        "UPDATE pharmacies SET publication_status = 'submitted', owner_declaration_accepted = TRUE, owner_declaration_at = NOW(), updated_at = NOW() WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .execute(&state.pool)
    .await?;

    let app_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO review_applications (pharmacy_id, submitted_by, status, missing_fields_json, owner_declaration)
        VALUES ($1, $2, 'submitted', '[]'::jsonb, $3)
        RETURNING application_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind("Owner confirmed information accuracy for platform review.")
    .fetch_one(&state.pool)
    .await?;

    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        "application.submit",
        "review_application",
        Some(&app_id.to_string()),
        None,
        Some(json!({ "status": "submitted" })),
        None,
    )
    .await;

    Ok(Json(json!({
        "application_id": app_id,
        "publication_status": "submitted"
    })))
}

pub async fn get_owner_history_and_checklist(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let _perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;

    let snapshots = sqlx::query(
        "SELECT snapshot_id, published_at, next_due_at, item_count, in_stock_count, out_of_stock_count FROM stock_snapshots WHERE pharmacy_id = $1 ORDER BY published_at DESC LIMIT 20",
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "snapshot_id": r.get::<Uuid, _>("snapshot_id"),
            "published_at": r.get::<DateTime<Utc>, _>("published_at"),
            "next_due_at": r.get::<DateTime<Utc>, _>("next_due_at"),
            "item_count": r.get::<i32, _>("item_count"),
            "in_stock_count": r.get::<i32, _>("in_stock_count"),
            "out_of_stock_count": r.get::<i32, _>("out_of_stock_count")
        })
    })
    .collect::<Vec<_>>();

    let batches = sqlx::query(
        "SELECT batch_id, source_filename, file_format, status, total_rows, valid_rows, error_rows, duplicate_rows, published_at, created_at FROM stock_import_batches WHERE pharmacy_id = $1 ORDER BY created_at DESC LIMIT 20",
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "batch_id": r.get::<Uuid, _>("batch_id"),
            "source_filename": r.get::<String, _>("source_filename"),
            "file_format": r.get::<String, _>("file_format"),
            "status": r.get::<String, _>("status"),
            "total_rows": r.get::<i32, _>("total_rows"),
            "valid_rows": r.get::<i32, _>("valid_rows"),
            "error_rows": r.get::<i32, _>("error_rows"),
            "duplicate_rows": r.get::<i32, _>("duplicate_rows"),
            "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at"),
            "created_at": r.get::<DateTime<Utc>, _>("created_at")
        })
    })
    .collect::<Vec<_>>();

    let checklist = sqlx::query(
        r#"
        SELECT cr.rule_code, cr.title_en, cr.title_hi, crv.version_number, crv.source_status,
               crv.effective_from, COALESCE(cc.status, 'incomplete') AS check_status,
               COALESCE(cc.applicability, 'applicable') AS applicability, cc.last_checked_at
        FROM compliance_rules cr
        JOIN LATERAL (
            SELECT * FROM compliance_rule_versions v WHERE v.rule_id = cr.rule_id ORDER BY v.version_number DESC LIMIT 1
        ) crv ON TRUE
        LEFT JOIN compliance_checks cc ON cc.rule_id = cr.rule_id AND cc.pharmacy_id = $1
        WHERE cr.is_active = TRUE
        ORDER BY cr.rule_code ASC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(|r| {
        json!({
            "rule_code": r.get::<String, _>("rule_code"),
            "title_en": r.get::<String, _>("title_en"),
            "title_hi": r.get::<String, _>("title_hi"),
            "version_number": r.get::<i32, _>("version_number"),
            "source_status": r.get::<String, _>("source_status"),
            "effective_from": r.get::<NaiveDate, _>("effective_from"),
            "status": r.get::<String, _>("check_status"),
            "applicability": r.get::<String, _>("applicability"),
            "last_checked_at": r.get::<Option<DateTime<Utc>>, _>("last_checked_at")
        })
    })
    .collect::<Vec<_>>();

    Ok(Json(json!({
        "snapshots": snapshots,
        "import_batches": batches,
        "checklist": checklist,
        "label": "Platform checklist progress (not government compliance)"
    })))
}

pub async fn get_owner_qr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<impl IntoResponse> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let _perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;

    let row = sqlx::query(
        "SELECT public_display_name, district, website_slug, last_stock_published_at FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let slug: String = row
        .get::<Option<String>, _>("website_slug")
        .ok_or_else(|| ApiError::BadRequest("Configure a subdomain slug first.".to_string()))?;
    let name: String = row.get("public_display_name");
    let district: String = row.get("district");
    let last_upd: Option<DateTime<Utc>> = row.get("last_stock_published_at");
    let public_url = state.config.tenant_public_url(&slug);
    let format = q.get("format").map(String::as_str).unwrap_or("svg");

    match format {
        "png" => {
            let bytes = generate_qr_png(&public_url, 12)?;
            Ok((
                StatusCode::OK,
                [(header::CONTENT_TYPE, "image/png".to_string())],
                bytes,
            )
                .into_response())
        }
        "pdf" => {
            let ist = last_upd
                .map(|dt| dt.with_timezone(&chrono_tz::Asia::Kolkata).format("%d %b %Y, %I:%M %p IST").to_string())
                .unwrap_or_else(|| "Not yet published".to_string());
            let bytes = generate_counter_poster_pdf(&name, &district, &public_url, &ist)?;
            let mut h = HeaderMap::new();
            h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
            if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{}-poster.pdf\"", slug)) {
                h.insert(header::CONTENT_DISPOSITION, v);
            }
            Ok((StatusCode::OK, h, bytes).into_response())
        }
        _ => {
            let svg = generate_qr_svg(&public_url)?;
            Ok((
                StatusCode::OK,
                [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8".to_string())],
                svg,
            )
                .into_response())
        }
    }
}

pub async fn list_notifications(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let rows = sqlx::query(
        r#"
        SELECT notification_id, pharmacy_id, category, title_en, title_hi, body_en, body_hi, is_read, created_at
        FROM notifications WHERE recipient_user_id = $1 ORDER BY created_at DESC LIMIT 50
        "#,
    )
    .bind(user.user_id)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "notification_id": r.get::<Uuid, _>("notification_id"),
                "pharmacy_id": r.get::<Option<Uuid>, _>("pharmacy_id"),
                "category": r.get::<String, _>("category"),
                "title_en": r.get::<String, _>("title_en"),
                "title_hi": r.get::<Option<String>, _>("title_hi"),
                "body_en": r.get::<String, _>("body_en"),
                "body_hi": r.get::<Option<String>, _>("body_hi"),
                "is_read": r.get::<bool, _>("is_read"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

pub async fn create_support_case(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateSupportCaseRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    if req.subject.trim().len() < 4 || req.description.trim().len() < 10 {
        return Err(ApiError::BadRequest("Provide a clear subject and description.".to_string()));
    }
    if let Some(pid) = req.pharmacy_id {
        let _ = require_pharmacy_access(&state.pool, &user, pid).await?;
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO support_cases (pharmacy_id, created_by, subject, description, priority) VALUES ($1, $2, $3, $4, $5) RETURNING case_id",
    )
    .bind(req.pharmacy_id)
    .bind(user.user_id)
    .bind(req.subject.trim())
    .bind(req.description.trim())
    .bind(req.priority.as_deref().unwrap_or("normal"))
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "case_id": id }))))
}
