use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    cache::TenantCache,
    error::{ApiError, ApiResult},
    models::{
        ContactInquiryRequest, PublicDisclaimers, PublicHospitalPrice, PublicInventoryItem,
        PublicLicence, PublicPharmacist, PublicPharmacyPage,
    },
    qr::{generate_counter_poster_pdf, generate_qr_svg},
    tenant::{check_slug_availability, resolve_published_tenant},
    validation::is_valid_email,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct HostQuery {
    pub host: Option<String>,
    pub search: Option<String>,
    pub availability: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SlugCheckQuery {
    pub slug: String,
}

#[derive(Debug, Deserialize)]
pub struct DirectoryQuery {
    pub district: Option<String>,
    pub category: Option<String>,
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Extracts hostname safely from explicit query/forwarded header/Host header.
/// Never blindly trusts unvalidated values; resolve_published_tenant normalizes & enforces allowlist.
fn pick_incoming_host(headers: &HeaderMap, query_host: Option<&str>) -> String {
    if let Some(h) = query_host.filter(|s| !s.trim().is_empty()) {
        return h.to_string();
    }
    if let Some(h) = headers
        .get("x-tenant-host")
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.trim().is_empty())
    {
        return h.to_string();
    }
    if let Some(h) = headers
        .get("x-forwarded-host")
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.trim().is_empty())
    {
        // Take first hop only if proxy chain sent multiple
        return h.split(',').next().unwrap_or(h).trim().to_string();
    }
    headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string()
}

/// Login-free, read-only, strictly allowlisted public pharmacy payload resolved by hostname.
pub async fn get_public_pharmacy_by_host(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HostQuery>,
) -> ApiResult<impl IntoResponse> {
    let raw_host = pick_incoming_host(&headers, query.host.as_deref());
    let resolved = resolve_published_tenant(
        &state.pool,
        &raw_host,
        &state.config.platform_root_domain,
        state.config.allow_dev_localhost_tenants,
    )
    .await?;

    let has_filter = query
        .search
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || query
            .availability
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty() && s != "all");

    let cache_key = TenantCache::key_for_host(&resolved.normalized_host);
    if !has_filter {
        if let Some(cached_json) = state.cache.get(&cache_key).await {
            let mut resp_headers = HeaderMap::new();
            resp_headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            resp_headers.insert(header::VARY, HeaderValue::from_static("Host, X-Tenant-Host"));
            resp_headers.insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=30, must-revalidate"),
            );
            resp_headers.insert("x-cache", HeaderValue::from_static("HIT"));
            return Ok((StatusCode::OK, resp_headers, cached_json));
        }
    }

    let page = fetch_public_page_allowlisted(
        &state,
        resolved.pharmacy_id,
        query.search.as_deref(),
        query.availability.as_deref(),
    )
    .await?;

    let serialized = serde_json::to_string(&page)
        .map_err(|e| ApiError::Internal(format!("Serialize public page failed: {}", e)))?;

    if !has_filter {
        state
            .cache
            .set(cache_key, resolved.pharmacy_id, serialized.clone())
            .await;
    }

    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    resp_headers.insert(header::VARY, HeaderValue::from_static("Host, X-Tenant-Host"));
    resp_headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=30, must-revalidate"),
    );
    resp_headers.insert("x-cache", HeaderValue::from_static("MISS"));

    Ok((StatusCode::OK, resp_headers, serialized))
}

/// Fetches ONLY explicitly allowlisted fields from public views.
pub async fn fetch_public_page_allowlisted(
    state: &AppState,
    pharmacy_id: Uuid,
    search: Option<&str>,
    availability: Option<&str>,
) -> ApiResult<PublicPharmacyPage> {
    let p_row = sqlx::query(
        r#"
        SELECT
            pharmacy_id, website_slug, registered_firm_name, public_display_name,
            pharmacy_category, custom_category_label, licence_holder_name,
            licensed_premises_address, city_town, district, state, pincode,
            public_phone, public_email, opening_hours_note, opening_hours_note_hi,
            holiday_note, holiday_note_hi, latitude, longitude,
            pricing_disclosure_enabled, last_stock_published_at, published_at
        FROM v_public_pharmacies
        WHERE pharmacy_id = $1
        LIMIT 1
        "#,
    )
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("Pharmacy page is unavailable.".to_string()))?;

    let slug: String = p_row.get::<Option<String>, _>("website_slug").unwrap_or_default();
    let public_url = state.config.tenant_public_url(&slug);
    let pricing_enabled: bool = p_row.get("pricing_disclosure_enabled");

    // Licences (allowlisted view — zero private evidence paths/notes)
    let lic_rows = sqlx::query(
        r#"
        SELECT licence_id, licence_form_type, licence_number, licence_holder_name,
               issuing_authority, issue_date, validity_type, valid_until,
               renewal_status, verification_status
        FROM v_public_drug_licenses
        WHERE pharmacy_id = $1
        ORDER BY licence_form_type ASC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?;

    let licences = lic_rows
        .into_iter()
        .map(|r| PublicLicence {
            licence_id: r.get("licence_id"),
            licence_form_type: r.get("licence_form_type"),
            licence_number: r.get("licence_number"),
            licence_holder_name: r.get("licence_holder_name"),
            issuing_authority: r.get("issuing_authority"),
            issue_date: r.get::<Option<NaiveDate>, _>("issue_date"),
            validity_type: r.get("validity_type"),
            valid_until: r.get::<Option<NaiveDate>, _>("valid_until"),
            renewal_status: r.get("renewal_status"),
            verification_status: r.get("verification_status"),
        })
        .collect();

    // Pharmacists (strict consent gate enforced in view)
    let ph_rows = sqlx::query(
        r#"
        SELECT pharmacist_id, full_name, qualification, state_pharmacy_council,
               registration_number, shift_note, consented_public_photo_path
        FROM v_public_pharmacists
        WHERE pharmacy_id = $1
        ORDER BY full_name ASC
        "#,
    )
    .bind(pharmacy_id)
    .fetch_all(&state.pool)
    .await?;

    let pharmacists = ph_rows
        .into_iter()
        .map(|r| PublicPharmacist {
            pharmacist_id: r.get("pharmacist_id"),
            full_name: r.get("full_name"),
            qualification: r.get("qualification"),
            state_pharmacy_council: r.get("state_pharmacy_council"),
            registration_number: r.get("registration_number"),
            shift_note: r.get("shift_note"),
            consented_public_photo_path: r.get("consented_public_photo_path"),
        })
        .collect();

    // Inventory (never returns private quantities, batch numbers, or expiry dates)
    let search_pattern = search
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));
    let avail_filter = availability
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "all");

    let inv_rows = sqlx::query(
        r#"
        SELECT inventory_id, medicine_name, brand_name, generic_name, composition,
               strength, dosage_form, pack_size, manufacturer, availability_status,
               mrp_amount, published_at
        FROM v_public_inventory
        WHERE pharmacy_id = $1
          AND ($2::text IS NULL OR
               lower(medicine_name) LIKE $2 OR
               lower(COALESCE(brand_name, '')) LIKE $2 OR
               lower(COALESCE(generic_name, '')) LIKE $2 OR
               lower(COALESCE(composition, '')) LIKE $2)
          AND ($3::text IS NULL OR availability_status = $3)
        ORDER BY medicine_name ASC
        LIMIT 500
        "#,
    )
    .bind(pharmacy_id)
    .bind(search_pattern)
    .bind(avail_filter)
    .fetch_all(&state.pool)
    .await?;

    let inventory = inv_rows
        .into_iter()
        .map(|r| PublicInventoryItem {
            inventory_id: r.get("inventory_id"),
            medicine_name: r.get("medicine_name"),
            brand_name: r.get("brand_name"),
            generic_name: r.get("generic_name"),
            composition: r.get("composition"),
            strength: r.get("strength"),
            dosage_form: r.get("dosage_form"),
            pack_size: r.get("pack_size"),
            manufacturer: r.get("manufacturer"),
            availability_status: r.get("availability_status"),
            mrp_amount: r.get::<Option<Decimal>, _>("mrp_amount"),
            published_at: r.get::<Option<DateTime<Utc>>, _>("published_at"),
        })
        .collect();

    // Conditional PTR/PTC pricing: ONLY when enabled for this pharmacy
    let hospital_prices = if pricing_enabled {
        let price_rows = sqlx::query(
            r#"
            SELECT price_id, manufacturer, brand_name, generic_composition,
                   strength, pack_size, ptr_amount, ptc_amount, mrp_amount,
                   effective_date, last_updated_at
            FROM v_public_hospital_prices
            WHERE pharmacy_id = $1
            ORDER BY brand_name ASC
            LIMIT 500
            "#,
        )
        .bind(pharmacy_id)
        .fetch_all(&state.pool)
        .await?;

        price_rows
            .into_iter()
            .map(|r| PublicHospitalPrice {
                price_id: r.get("price_id"),
                manufacturer: r.get("manufacturer"),
                brand_name: r.get("brand_name"),
                generic_composition: r.get("generic_composition"),
                strength: r.get("strength"),
                pack_size: r.get("pack_size"),
                ptr_amount: r.get::<Option<Decimal>, _>("ptr_amount"),
                ptc_amount: r.get::<Option<Decimal>, _>("ptc_amount"),
                mrp_amount: r.get::<Option<Decimal>, _>("mrp_amount"),
                effective_date: r.get("effective_date"),
                last_updated_at: r.get("last_updated_at"),
            })
            .collect()
    } else {
        vec![]
    };

    Ok(PublicPharmacyPage {
        pharmacy_id,
        website_slug: slug,
        public_url,
        registered_firm_name: p_row.get("registered_firm_name"),
        public_display_name: p_row.get("public_display_name"),
        pharmacy_category: p_row.get("pharmacy_category"),
        custom_category_label: p_row.get("custom_category_label"),
        licence_holder_name: p_row.get("licence_holder_name"),
        licensed_premises_address: p_row.get("licensed_premises_address"),
        city_town: p_row.get("city_town"),
        district: p_row.get("district"),
        state: p_row.get("state"),
        pincode: p_row.get("pincode"),
        public_phone: p_row.get("public_phone"),
        public_email: p_row.get("public_email"),
        opening_hours_note: p_row.get("opening_hours_note"),
        opening_hours_note_hi: p_row.get("opening_hours_note_hi"),
        holiday_note: p_row.get("holiday_note"),
        holiday_note_hi: p_row.get("holiday_note_hi"),
        latitude: p_row.get("latitude"),
        longitude: p_row.get("longitude"),
        pricing_disclosure_enabled: pricing_enabled,
        last_stock_published_at: p_row.get("last_stock_published_at"),
        published_at: p_row.get("published_at"),
        licences,
        pharmacists,
        inventory,
        hospital_prices,
        disclaimers: PublicDisclaimers {
            availability_en: "Availability can change. Please contact the pharmacy to confirm before visiting.".to_string(),
            availability_hi: "उपलब्धता बदल सकती है। कृपया आने से पहले पुष्टि के लिए फार्मेसी से संपर्क करें।".to_string(),
            platform_en: "Information transparency page only — not an online pharmacy, not a government portal, and platform review is not government certification.".to_string(),
            platform_hi: "यह केवल सूचना पारदर्शिता पृष्ठ है — यह ऑनलाइन फ़ार्मेसी या सरकारी पोर्टल नहीं है, और प्लेटफ़ॉर्म समीक्षा सरकारी प्रमाणन नहीं है।".to_string(),
        },
    })
}

/// Public QR SVG for a published tenant (encodes ONLY public URL).
pub async fn get_public_qr_svg(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HostQuery>,
) -> ApiResult<impl IntoResponse> {
    let raw_host = pick_incoming_host(&headers, query.host.as_deref());
    let resolved = resolve_published_tenant(
        &state.pool,
        &raw_host,
        &state.config.platform_root_domain,
        state.config.allow_dev_localhost_tenants,
    )
    .await?;
    let url = state.config.tenant_public_url(&resolved.slug);
    let svg = generate_qr_svg(&url)?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        svg,
    ))
}

/// Public directory of published pharmacies (allows browsing sample tenants without guessing slugs).
pub async fn list_public_directory(
    State(state): State<AppState>,
    Query(query): Query<DirectoryQuery>,
) -> ApiResult<Json<Value>> {
    let limit = query.limit.unwrap_or(24).clamp(1, 100);
    let offset = query.offset.unwrap_or(0).max(0);
    let district = query
        .district
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());
    let category = query
        .category
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty() && s != "all");
    let q = query
        .q
        .map(|s| format!("%{}%", s.trim().to_lowercase()))
        .filter(|s| s.len() > 2);

    let rows = sqlx::query(
        r#"
        SELECT pharmacy_id, website_slug, registered_firm_name, public_display_name,
               pharmacy_category, district, state, pincode, pricing_disclosure_enabled,
               last_stock_published_at, published_at
        FROM v_public_pharmacies
        WHERE ($1::text IS NULL OR lower(district) = $1)
          AND ($2::text IS NULL OR pharmacy_category = $2)
          AND ($3::text IS NULL OR lower(public_display_name) LIKE $3 OR lower(registered_firm_name) LIKE $3 OR lower(district) LIKE $3)
        ORDER BY public_display_name ASC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(district)
    .bind(category)
    .bind(q)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let slug: String = r.get::<Option<String>, _>("website_slug").unwrap_or_default();
            json!({
                "pharmacy_id": r.get::<Uuid, _>("pharmacy_id"),
                "website_slug": slug,
                "public_url": state.config.tenant_public_url(&slug),
                "registered_firm_name": r.get::<String, _>("registered_firm_name"),
                "public_display_name": r.get::<String, _>("public_display_name"),
                "pharmacy_category": r.get::<String, _>("pharmacy_category"),
                "district": r.get::<String, _>("district"),
                "state": r.get::<String, _>("state"),
                "pincode": r.get::<String, _>("pincode"),
                "pricing_disclosure_enabled": r.get::<bool, _>("pricing_disclosure_enabled"),
                "last_stock_published_at": r.get::<Option<DateTime<Utc>>, _>("last_stock_published_at"),
                "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at")
            })
        })
        .collect();

    Ok(Json(json!({ "items": items, "limit": limit, "offset": offset })))
}

/// Checks slug format, reserved words, and uniqueness.
pub async fn check_slug(
    State(state): State<AppState>,
    Query(query): Query<SlugCheckQuery>,
) -> ApiResult<Json<Value>> {
    let normalized = query.slug.trim().to_lowercase();
    let (available, reason) = check_slug_availability(&state.pool, &normalized).await?;
    Ok(Json(json!({
        "slug": normalized,
        "available": available,
        "reason": reason,
        "preview_url": if available { Some(state.config.tenant_public_url(&normalized)) } else { None }
    })))
}

/// Submits a general contact inquiry (no patient health data accepted).
pub async fn submit_contact_inquiry(
    State(state): State<AppState>,
    Json(req): Json<ContactInquiryRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    if req.name.trim().len() < 2 || req.name.len() > 120 {
        return Err(ApiError::BadRequest("Please provide your name.".to_string()));
    }
    if !is_valid_email(&req.email) {
        return Err(ApiError::BadRequest("Please provide a valid email address.".to_string()));
    }
    if req.message.trim().len() < 10 || req.message.len() > 2000 {
        return Err(ApiError::BadRequest("Message must be between 10 and 2000 characters.".to_string()));
    }

    let id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO contact_inquiries (name, email, phone, organization, topic, message)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING inquiry_id
        "#,
    )
    .bind(req.name.trim())
    .bind(req.email.trim().to_lowercase())
    .bind(req.phone.as_deref().map(str::trim))
    .bind(req.organization.as_deref().map(str::trim))
    .bind(req.topic.as_deref().unwrap_or("general"))
    .bind(req.message.trim())
    .fetch_one(&state.pool)
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "inquiry_id": id,
            "message": "Your inquiry has been recorded. Do not submit patient medical details or prescriptions."
        })),
    ))
}

/// Public preview of a poster PDF for published tenant (also exposed under authenticated owner routes).
pub async fn get_public_poster_pdf(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HostQuery>,
) -> ApiResult<impl IntoResponse> {
    let raw_host = pick_incoming_host(&headers, query.host.as_deref());
    let resolved = resolve_published_tenant(
        &state.pool,
        &raw_host,
        &state.config.platform_root_domain,
        state.config.allow_dev_localhost_tenants,
    )
    .await?;

    let row = sqlx::query(
        "SELECT public_display_name, district, last_stock_published_at FROM v_public_pharmacies WHERE pharmacy_id = $1",
    )
    .bind(resolved.pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let name: String = row.get("public_display_name");
    let district: String = row.get("district");
    let last_upd: Option<DateTime<Utc>> = row.get("last_stock_published_at");
    let last_upd_ist = last_upd
        .map(|dt| dt.with_timezone(&chrono_tz::Asia::Kolkata).format("%d %b %Y, %I:%M %p IST").to_string())
        .unwrap_or_else(|| "Not yet published".to_string());

    let url = state.config.tenant_public_url(&resolved.slug);
    let pdf_bytes = generate_counter_poster_pdf(&name, &district, &url, &last_upd_ist)?;

    let mut h = HeaderMap::new();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
    let disp = format!("inline; filename=\"{}-qr-poster.pdf\"", resolved.slug);
    if let Ok(v) = HeaderValue::from_str(&disp) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    Ok((StatusCode::OK, h, pdf_bytes))
}
