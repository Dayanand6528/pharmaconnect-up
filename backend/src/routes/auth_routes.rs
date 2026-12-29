use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde_json::{json, Value};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    audit::record_audit,
    auth::{authenticate_request, hash_password, issue_jwt, verify_password},
    error::{ApiError, ApiResult},
    models::{AuthResponse, LoginRequest, RegisterRequest, UserSummary},
    validation::is_valid_email,
    AppState,
};

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> ApiResult<(StatusCode, Json<AuthResponse>)> {
    if !req.accept_terms {
        return Err(ApiError::BadRequest(
            "You must accept the platform terms and privacy notice to register.".to_string(),
        ));
    }
    if req.full_name.trim().len() < 2 || req.full_name.len() > 120 {
        return Err(ApiError::BadRequest("Full name must be between 2 and 120 characters.".to_string()));
    }
    let email = req.email.trim().to_lowercase();
    if !is_valid_email(&email) {
        return Err(ApiError::BadRequest("Please provide a valid email address.".to_string()));
    }
    if req.password.len() < 8 || req.password.len() > 128 {
        return Err(ApiError::BadRequest("Password must be at least 8 characters.".to_string()));
    }

    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT user_id FROM users WHERE email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.pool)
            .await?;
    if exists.is_some() {
        return Err(ApiError::Conflict("An account with this email already exists.".to_string()));
    }

    let lang = match req.preferred_lang.as_deref() {
        Some("hi") => "hi",
        _ => "en",
    };
    let password_hash = hash_password(&req.password)?;

    let user_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO users (email, phone, full_name, password_hash, preferred_lang, terms_accepted_at)
        VALUES ($1, $2, $3, $4, $5, NOW())
        RETURNING user_id
        "#,
    )
    .bind(&email)
    .bind(req.phone.as_deref().map(str::trim))
    .bind(req.full_name.trim())
    .bind(&password_hash)
    .bind(lang)
    .fetch_one(&state.pool)
    .await?;

    sqlx::query(
        "INSERT INTO user_roles (user_id, role_name) VALUES ($1, 'pharmacy_owner') ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .execute(&state.pool)
    .await?;

    record_audit(
        &state.pool,
        None,
        Some(user_id),
        Some("pharmacy_owner"),
        "auth.register",
        "user",
        Some(&user_id.to_string()),
        None,
        Some(json!({ "email": email, "lang": lang })),
        None,
    )
    .await;

    let token = issue_jwt(user_id, &email, state.config.active_jwt_secret())?;

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            user: UserSummary {
                user_id,
                email,
                full_name: req.full_name.trim().to_string(),
                roles: vec!["pharmacy_owner".to_string()],
                preferred_lang: lang.to_string(),
            },
        }),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<AuthResponse>> {
    let email = req.email.trim().to_lowercase();
    if !is_valid_email(&email) || req.password.is_empty() {
        return Err(ApiError::Unauthorized("Invalid email or password.".to_string()));
    }

    let row = sqlx::query(
        r#"
        SELECT user_id, email, full_name, password_hash, preferred_lang, is_active
        FROM users WHERE email = $1 LIMIT 1
        "#,
    )
    .bind(&email)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::Unauthorized("Invalid email or password.".to_string()))?;

    if !row.get::<bool, _>("is_active") {
        return Err(ApiError::Forbidden("Account is deactivated.".to_string()));
    }

    let stored_hash: Option<String> = row.get("password_hash");
    let valid = match stored_hash {
        Some(ref h) => verify_password(&req.password, h),
        None => {
            // Dev seed convenience strictly gated by AUTH_ALLOW_LOCAL_DEV_TOKENS=true
            state.config.auth_allow_local_dev_tokens
                && req.password == "DemoPass@2026!"
                && email.ends_with("@example.invalid")
        }
    };

    if !valid {
        return Err(ApiError::Unauthorized("Invalid email or password.".to_string()));
    }

    let user_id: Uuid = row.get("user_id");
    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT role_name FROM user_roles WHERE user_id = $1 ORDER BY role_name",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;

    let token = issue_jwt(user_id, &email, state.config.active_jwt_secret())?;

    Ok(Json(AuthResponse {
        token,
        user: UserSummary {
            user_id,
            email: row.get("email"),
            full_name: row.get("full_name"),
            roles,
            preferred_lang: row.get("preferred_lang"),
        },
    }))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    Ok(Json(json!({ "user": user })))
}
