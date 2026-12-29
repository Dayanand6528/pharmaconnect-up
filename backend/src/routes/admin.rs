use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    audit::record_audit,
    auth::{authenticate_request, require_super_admin, require_support_or_super},
    error::{ApiError, ApiResult},
    models::{AdminDecisionRequest, AdminRuleVersionRequest, AdminSlugChangeRequest},
    tenant::check_slug_availability,
    AppState,
};

pub async fn admin_overview(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;

    let total_pharmacies: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pharmacies")
        .fetch_one(&state.pool)
        .await?;
    let published_pharmacies: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pharmacies WHERE publication_status = 'published'",
    )
    .fetch_one(&state.pool)
    .await?;
    let pending_apps: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM review_applications WHERE status IN ('submitted', 'in_review')",
    )
    .fetch_one(&state.pool)
    .await?;
    let overdue_stock: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pharmacies WHERE publication_status = 'published' AND next_stock_due_at < NOW()",
    )
    .fetch_one(&state.pool)
    .await?;
    let open_cases: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM support_cases WHERE status IN ('open', 'in_progress', 'escalated')",
    )
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({
        "metrics": {
            "total_pharmacies": total_pharmacies,
            "published_pharmacies": published_pharmacies,
            "pending_applications": pending_apps,
            "stock_updates_overdue": overdue_stock,
            "open_support_cases": open_cases
        }
    })))
}

pub async fn list_all_tenants(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;

    let rows = sqlx::query(
        r#"
        SELECT p.pharmacy_id, p.registered_firm_name, p.public_display_name, p.pharmacy_category,
               p.district, p.website_slug, p.publication_status, p.pricing_disclosure_enabled,
               p.last_stock_published_at, p.next_stock_due_at, p.published_at, p.updated_at,
               u.email AS owner_email
        FROM pharmacies p
        JOIN users u ON u.user_id = p.owner_user_id
        ORDER BY p.updated_at DESC
        LIMIT 200
        "#,
    )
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
                "website_slug": slug,
                "public_url": slug.as_deref().map(|s| state.config.tenant_public_url(s)),
                "publication_status": r.get::<String, _>("publication_status"),
                "pricing_disclosure_enabled": r.get::<bool, _>("pricing_disclosure_enabled"),
                "last_stock_published_at": r.get::<Option<DateTime<Utc>>, _>("last_stock_published_at"),
                "next_stock_due_at": r.get::<Option<DateTime<Utc>>, _>("next_stock_due_at"),
                "published_at": r.get::<Option<DateTime<Utc>>, _>("published_at"),
                "updated_at": r.get::<DateTime<Utc>, _>("updated_at"),
                "owner_email": r.get::<String, _>("owner_email")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

pub async fn list_applications(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;

    let rows = sqlx::query(
        r#"
        SELECT ra.application_id, ra.pharmacy_id, ra.status, ra.rule_version_tag,
               ra.missing_fields_json, ra.owner_declaration, ra.submitted_at, ra.decided_at,
               p.public_display_name, p.district, p.pharmacy_category, p.website_slug
        FROM review_applications ra
        JOIN pharmacies p ON p.pharmacy_id = ra.pharmacy_id
        ORDER BY ra.submitted_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "application_id": r.get::<Uuid, _>("application_id"),
                "pharmacy_id": r.get::<Uuid, _>("pharmacy_id"),
                "status": r.get::<String, _>("status"),
                "rule_version_tag": r.get::<String, _>("rule_version_tag"),
                "missing_fields": r.get::<Value, _>("missing_fields_json"),
                "owner_declaration": r.get::<Option<String>, _>("owner_declaration"),
                "submitted_at": r.get::<DateTime<Utc>, _>("submitted_at"),
                "decided_at": r.get::<Option<DateTime<Utc>>, _>("decided_at"),
                "public_display_name": r.get::<String, _>("public_display_name"),
                "district": r.get::<String, _>("district"),
                "pharmacy_category": r.get::<String, _>("pharmacy_category"),
                "website_slug": r.get::<Option<String>, _>("website_slug")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

/// Applies a reasoned, audited platform review decision (Super Admin only).
pub async fn decide_tenant(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<AdminDecisionRequest>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_super_admin(&user)?;

    if req.reason.trim().len() < 5 {
        return Err(ApiError::BadRequest(
            "A clear written reason (at least 5 characters) is required for every review decision.".to_string(),
        ));
    }

    let p_row = sqlx::query(
        "SELECT owner_user_id, website_slug, publication_status, public_display_name FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("Pharmacy not found.".to_string()))?;

    let owner_user_id: Uuid = p_row.get("owner_user_id");
    let slug: Option<String> = p_row.get("website_slug");
    let prev_status: String = p_row.get("publication_status");
    let display_name: String = p_row.get("public_display_name");

    let (new_status, domain_status, verif_status, notif_cat) = match req.decision.as_str() {
        "approve" | "publish" => ("published", "active", "verified", "publication"),
        "restore" => ("published", "active", "verified", "approval"),
        "suspend" => ("suspended", "suspended", "verified", "suspension"),
        "reject" => ("rejected", "inactive", "pending", "rejection"),
        "request_correction" => ("correction_requested", "inactive", "pending", "correction"),
        _ => return Err(ApiError::BadRequest("Unsupported decision value.".to_string())),
    };

    let mut tx = state.pool.begin().await?;
    sqlx::query(
        r#"
        UPDATE pharmacies
        SET publication_status = $1,
            suspension_reason = CASE WHEN $1 = 'suspended' THEN $2 ELSE NULL END,
            published_at = CASE WHEN $1 = 'published' THEN COALESCE(published_at, NOW()) ELSE published_at END,
            updated_at = NOW()
        WHERE pharmacy_id = $3
        "#,
    )
    .bind(new_status)
    .bind(req.reason.trim())
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;

    if let Some(ref s) = slug {
        let hostname = format!("{}.{}", s, state.config.platform_root_domain.to_lowercase());
        sqlx::query(
            r#"
            INSERT INTO tenant_domains (pharmacy_id, hostname, domain_type, slug, verification_status, domain_status, is_primary, verified_at)
            VALUES ($1, $2, 'subdomain', $3, $4, $5, TRUE, CASE WHEN $4 = 'verified' THEN NOW() ELSE NULL END)
            ON CONFLICT (hostname) DO UPDATE SET
                verification_status = EXCLUDED.verification_status,
                domain_status = EXCLUDED.domain_status,
                verified_at = CASE WHEN EXCLUDED.verification_status = 'verified' THEN COALESCE(tenant_domains.verified_at, NOW()) ELSE tenant_domains.verified_at END,
                updated_at = NOW()
            "#,
        )
        .bind(pharmacy_id)
        .bind(&hostname)
        .bind(s)
        .bind(verif_status)
        .bind(domain_status)
        .execute(&mut *tx)
        .await?;

        if new_status == "published" {
            let public_url = state.config.tenant_public_url(s);
            sqlx::query(
                r#"
                INSERT INTO public_websites (pharmacy_id, slug, is_published, published_at, rule_version_tag)
                VALUES ($1, $2, TRUE, NOW(), $3)
                ON CONFLICT (pharmacy_id) DO UPDATE SET
                    slug = EXCLUDED.slug, is_published = TRUE, published_at = COALESCE(public_websites.published_at, NOW()), updated_at = NOW()
                "#,
            )
            .bind(pharmacy_id)
            .bind(s)
            .bind(req.rule_version_tag.as_deref().unwrap_or("v1-unverified-draft"))
            .execute(&mut *tx)
            .await?;

            sqlx::query(
                r#"
                INSERT INTO qr_codes (pharmacy_id, public_url)
                VALUES ($1, $2)
                ON CONFLICT (pharmacy_id) DO UPDATE SET public_url = EXCLUDED.public_url, updated_at = NOW()
                "#,
            )
            .bind(pharmacy_id)
            .bind(&public_url)
            .execute(&mut *tx)
            .await?;
        }
    }

    sqlx::query(
        r#"
        INSERT INTO review_decisions (pharmacy_id, decided_by, decision, reason, rule_version_tag, decision_notes_private)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(&req.decision)
    .bind(req.reason.trim())
    .bind(req.rule_version_tag.as_deref().unwrap_or("v1-unverified-draft"))
    .bind(req.decision_notes_private.as_deref())
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE review_applications SET status = $1, decided_at = NOW(), updated_at = NOW() WHERE pharmacy_id = $2 AND status IN ('submitted', 'in_review')",
    )
    .bind(match req.decision.as_str() {
        "approve" | "publish" => "approved",
        "reject" => "rejected",
        "request_correction" => "correction_requested",
        _ => "approved",
    })
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO notifications (pharmacy_id, recipient_user_id, category, title_en, body_en)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(pharmacy_id)
    .bind(owner_user_id)
    .bind(notif_cat)
    .bind(format!("Platform review update: {}", new_status.replace('_', " ")))
    .bind(format!(
        "Platform review status for '{}' changed to '{}'. Reason: {}. (Platform decision — not a government approval or notice.)",
        display_name, new_status, req.reason.trim()
    ))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    state.cache.invalidate_pharmacy(pharmacy_id).await;

    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some("super_admin"),
        &format!("tenant.{}", req.decision),
        "pharmacy",
        Some(&pharmacy_id.to_string()),
        Some(json!({ "publication_status": prev_status })),
        Some(json!({ "publication_status": new_status })),
        Some(req.reason.trim()),
    )
    .await;

    Ok(Json(json!({
        "pharmacy_id": pharmacy_id,
        "publication_status": new_status,
        "note": "Platform decision recorded and audited."
    })))
}

pub async fn change_tenant_slug(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    Json(req): Json<AdminSlugChangeRequest>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_super_admin(&user)?;

    if !req.confirm_qr_impact {
        return Err(ApiError::BadRequest(
            "Confirm QR/printed poster URL impact before changing a pharmacy slug.".to_string(),
        ));
    }
    let clean_slug = req.new_slug.trim().to_lowercase();
    let (ok, reason) = check_slug_availability(&state.pool, &clean_slug).await?;
    if !ok {
        return Err(ApiError::Conflict(reason.unwrap_or_else(|| "Slug unavailable.".to_string())));
    }

    let old_slug: Option<String> = sqlx::query_scalar(
        "SELECT website_slug FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let new_host = format!("{}.{}", clean_slug, state.config.platform_root_domain.to_lowercase());
    let new_url = state.config.tenant_public_url(&clean_slug);

    let mut tx = state.pool.begin().await?;
    sqlx::query("UPDATE pharmacies SET website_slug = $1, updated_at = NOW() WHERE pharmacy_id = $2")
        .bind(&clean_slug)
        .bind(pharmacy_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE tenant_domains SET domain_status = 'retired', is_primary = FALSE, updated_at = NOW() WHERE pharmacy_id = $1 AND domain_type = 'subdomain'",
    )
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"
        INSERT INTO tenant_domains (pharmacy_id, hostname, domain_type, slug, verification_status, domain_status, is_primary, verified_at)
        VALUES ($1, $2, 'subdomain', $3, 'verified', 'active', TRUE, NOW())
        "#,
    )
    .bind(pharmacy_id)
    .bind(&new_host)
    .bind(&clean_slug)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE qr_codes SET public_url = $1, url_version = url_version + 1, updated_at = NOW() WHERE pharmacy_id = $2",
    )
    .bind(&new_url)
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE public_websites SET slug = $1, updated_at = NOW() WHERE pharmacy_id = $2",
    )
    .bind(&clean_slug)
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some("super_admin"),
        "tenant.slug_change",
        "pharmacy",
        Some(&pharmacy_id.to_string()),
        Some(json!({ "website_slug": old_slug })),
        Some(json!({ "website_slug": clean_slug, "new_url": new_url })),
        Some(req.reason.trim()),
    )
    .await;

    Ok(Json(json!({ "new_slug": clean_slug, "public_url": new_url })))
}

pub async fn list_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;

    let rows = sqlx::query(
        r#"
        SELECT cr.rule_id, cr.rule_code, cr.title_en, cr.title_hi, cr.category_scope, cr.is_active,
               crv.rule_version_id, crv.version_number, crv.is_required, crv.publicly_visible,
               crv.effective_from, crv.effective_to, crv.source_status, crv.source_note
        FROM compliance_rules cr
        LEFT JOIN LATERAL (
            SELECT * FROM compliance_rule_versions v WHERE v.rule_id = cr.rule_id ORDER BY v.version_number DESC LIMIT 1
        ) crv ON TRUE
        ORDER BY cr.rule_code ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "rule_id": r.get::<Uuid, _>("rule_id"),
                "rule_code": r.get::<String, _>("rule_code"),
                "title_en": r.get::<String, _>("title_en"),
                "title_hi": r.get::<String, _>("title_hi"),
                "category_scope": r.get::<Vec<String>, _>("category_scope"),
                "is_active": r.get::<bool, _>("is_active"),
                "version_number": r.get::<Option<i32>, _>("version_number"),
                "is_required": r.get::<Option<bool>, _>("is_required"),
                "publicly_visible": r.get::<Option<bool>, _>("publicly_visible"),
                "effective_from": r.get::<Option<NaiveDate>, _>("effective_from"),
                "effective_to": r.get::<Option<NaiveDate>, _>("effective_to"),
                "source_status": r.get::<Option<String>, _>("source_status"),
                "source_note": r.get::<Option<String>, _>("source_note")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

pub async fn add_rule_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(rule_id): Path<Uuid>,
    Json(req): Json<AdminRuleVersionRequest>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_super_admin(&user)?;

    let max_v: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_number), 0) FROM compliance_rule_versions WHERE rule_id = $1",
    )
    .bind(rule_id)
    .fetch_one(&state.pool)
    .await?;
    let next_v = max_v + 1;

    let version_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO compliance_rule_versions
            (rule_id, version_number, is_required, publicly_visible, effective_from, effective_to, source_status, source_note, config_json, created_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING rule_version_id
        "#,
    )
    .bind(rule_id)
    .bind(next_v)
    .bind(req.is_required)
    .bind(req.publicly_visible)
    .bind(req.effective_from)
    .bind(req.effective_to)
    .bind(&req.source_status)
    .bind(req.source_note.as_deref())
    .bind(req.config_json.unwrap_or_else(|| json!({})))
    .bind(user.user_id)
    .fetch_one(&state.pool)
    .await?;

    record_audit(
        &state.pool,
        None,
        Some(user.user_id),
        Some("super_admin"),
        "rule.new_version",
        "compliance_rule",
        Some(&rule_id.to_string()),
        None,
        Some(json!({ "version_number": next_v, "source_status": req.source_status })),
        req.source_note.as_deref(),
    )
    .await;

    Ok((StatusCode::CREATED, Json(json!({ "rule_version_id": version_id, "version_number": next_v }))))
}

pub async fn list_reserved_slugs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;
    let rows = sqlx::query("SELECT slug, reason, created_at FROM reserved_slugs ORDER BY slug ASC")
        .fetch_all(&state.pool)
        .await?;
    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| json!({
            "slug": r.get::<String, _>("slug"),
            "reason": r.get::<String, _>("reason"),
            "created_at": r.get::<DateTime<Utc>, _>("created_at")
        }))
        .collect();
    Ok(Json(json!({ "items": items })))
}

pub async fn add_reserved_slug(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_super_admin(&user)?;
    let slug = body
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let reason = body
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("Reserved by platform administrator");
    if slug.len() < 2 || slug.len() > 48 {
        return Err(ApiError::BadRequest("Invalid slug length.".to_string()));
    }
    sqlx::query(
        "INSERT INTO reserved_slugs (slug, reason, created_by) VALUES ($1, $2, $3) ON CONFLICT (slug) DO UPDATE SET reason = EXCLUDED.reason",
    )
    .bind(&slug)
    .bind(reason)
    .bind(user.user_id)
    .execute(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "slug": slug }))))
}

pub async fn list_audit_logs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_super_admin(&user)?;

    let rows = sqlx::query(
        r#"
        SELECT audit_id, pharmacy_id, actor_user_id, actor_role, action, entity_type, entity_id,
               before_json, after_json, reason, created_at
        FROM audit_logs ORDER BY created_at DESC LIMIT 150
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "audit_id": r.get::<Uuid, _>("audit_id"),
                "pharmacy_id": r.get::<Option<Uuid>, _>("pharmacy_id"),
                "actor_user_id": r.get::<Option<Uuid>, _>("actor_user_id"),
                "actor_role": r.get::<Option<String>, _>("actor_role"),
                "action": r.get::<String, _>("action"),
                "entity_type": r.get::<String, _>("entity_type"),
                "entity_id": r.get::<Option<String>, _>("entity_id"),
                "before_json": r.get::<Option<Value>, _>("before_json"),
                "after_json": r.get::<Option<Value>, _>("after_json"),
                "reason": r.get::<Option<String>, _>("reason"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}

pub async fn list_support_cases(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    require_support_or_super(&user)?;

    let rows = if user.is_super_admin() {
        sqlx::query(
            "SELECT case_id, pharmacy_id, subject, description, priority, status, assigned_admin_id, created_at FROM support_cases ORDER BY created_at DESC LIMIT 100",
        )
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query(
            "SELECT case_id, pharmacy_id, subject, description, priority, status, assigned_admin_id, created_at FROM support_cases WHERE assigned_admin_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(user.user_id)
        .fetch_all(&state.pool)
        .await?
    };

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "case_id": r.get::<Uuid, _>("case_id"),
                "pharmacy_id": r.get::<Option<Uuid>, _>("pharmacy_id"),
                "subject": r.get::<String, _>("subject"),
                "description": r.get::<String, _>("description"),
                "priority": r.get::<String, _>("priority"),
                "status": r.get::<String, _>("status"),
                "assigned_admin_id": r.get::<Option<Uuid>, _>("assigned_admin_id"),
                "created_at": r.get::<DateTime<Utc>, _>("created_at")
            })
        })
        .collect();
    Ok(Json(json!({ "items": items })))
}
