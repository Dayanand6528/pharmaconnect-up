use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use password_hash::rand_core::OsRng;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{config::AppConfig, error::{ApiError, ApiResult}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: Option<String>,
    pub exp: usize,
    pub iat: usize,
    pub iss: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub full_name: String,
    pub roles: Vec<String>,
}

impl AuthUser {
    pub fn is_super_admin(&self) -> bool {
        self.roles.iter().any(|r| r == "super_admin")
    }

    pub fn is_support_admin(&self) -> bool {
        self.roles
            .iter()
            .any(|r| r == "support_admin" || r == "super_admin")
    }

    pub fn primary_role(&self) -> &str {
        if self.is_super_admin() {
            "super_admin"
        } else if self.is_support_admin() {
            "support_admin"
        } else if self.roles.iter().any(|r| r == "pharmacy_owner") {
            "pharmacy_owner"
        } else {
            "pharmacy_staff"
        }
    }
}

pub fn hash_password(password: &str) -> ApiResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ApiError::Internal(format!("Password hash error: {}", e)))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn issue_jwt(user_id: Uuid, email: &str, secret: &str) -> ApiResult<String> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        email: Some(email.to_string()),
        iat: now.timestamp() as usize,
        exp: (now + Duration::hours(24)).timestamp() as usize,
        iss: Some("pharmaconnect-up".to_string()),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| ApiError::Internal(format!("JWT encode error: {}", e)))
}

pub fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
}

pub async fn authenticate_request(
    pool: &PgPool,
    config: &AppConfig,
    headers: &HeaderMap,
) -> ApiResult<AuthUser> {
    let token = extract_bearer_token(headers)
        .ok_or_else(|| ApiError::Unauthorized("Missing bearer authorization token.".to_string()))?;

    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(config.active_jwt_secret().as_bytes()),
        &validation,
    )
    .map_err(|_| ApiError::Unauthorized("Invalid or expired session token.".to_string()))?;

    let user_id = Uuid::parse_str(&token_data.claims.sub)
        .map_err(|_| ApiError::Unauthorized("Invalid token subject.".to_string()))?;

    let user_row = sqlx::query(
        "SELECT user_id, email, full_name, is_active FROM users WHERE user_id = $1 LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiError::Unauthorized("Account not found.".to_string()))?;

    if !user_row.get::<bool, _>("is_active") {
        return Err(ApiError::Forbidden("Account is deactivated.".to_string()));
    }

    let roles: Vec<String> = sqlx::query_scalar(
        "SELECT role_name FROM user_roles WHERE user_id = $1 ORDER BY role_name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(AuthUser {
        user_id,
        email: user_row.get("email"),
        full_name: user_row.get("full_name"),
        roles,
    })
}

#[derive(Debug, Clone)]
pub struct PharmacyPermission {
    pub is_owner: bool,
    pub can_edit_profile: bool,
    pub can_manage_stock: bool,
    pub can_import_stock: bool,
    pub can_manage_pricing: bool,
    pub can_manage_staff: bool,
}

/// Strictly authorizes access to a single pharmacy_id server-side.
/// Never trusts browser-supplied tenant IDs without DB membership check.
pub async fn require_pharmacy_access(
    pool: &PgPool,
    user: &AuthUser,
    pharmacy_id: Uuid,
) -> ApiResult<PharmacyPermission> {
    if user.is_super_admin() {
        return Ok(PharmacyPermission {
            is_owner: false,
            can_edit_profile: true,
            can_manage_stock: true,
            can_import_stock: true,
            can_manage_pricing: true,
            can_manage_staff: true,
        });
    }

    // Check direct ownership
    let owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT owner_user_id FROM pharmacies WHERE pharmacy_id = $1 LIMIT 1",
    )
    .bind(pharmacy_id)
    .fetch_optional(pool)
    .await?;

    if owner.is_none() {
        return Err(ApiError::NotFound("Pharmacy not found.".to_string()));
    }
    if owner == Some(user.user_id) {
        return Ok(PharmacyPermission {
            is_owner: true,
            can_edit_profile: true,
            can_manage_stock: true,
            can_import_stock: true,
            can_manage_pricing: true,
            can_manage_staff: true,
        });
    }

    // Check active staff membership
    let member = sqlx::query(
        r#"
        SELECT member_role, can_edit_profile, can_manage_stock, can_import_stock, can_manage_pricing, can_manage_staff
        FROM pharmacy_members
        WHERE pharmacy_id = $1 AND user_id = $2 AND is_active = TRUE
        LIMIT 1
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .fetch_optional(pool)
    .await?;

    if let Some(m) = member {
        let is_owner = m.get::<String, _>("member_role") == "owner";
        return Ok(PharmacyPermission {
            is_owner,
            can_edit_profile: is_owner || m.get::<bool, _>("can_edit_profile"),
            can_manage_stock: is_owner || m.get::<bool, _>("can_manage_stock"),
            can_import_stock: is_owner || m.get::<bool, _>("can_import_stock"),
            can_manage_pricing: is_owner || m.get::<bool, _>("can_manage_pricing"),
            can_manage_staff: is_owner || m.get::<bool, _>("can_manage_staff"),
        });
    }

    // Support admin: read-only access ONLY if assigned to an active case for this tenant
    if user.is_support_admin() {
        let assigned: Option<Uuid> = sqlx::query_scalar(
            r#"
            SELECT case_id FROM support_cases
            WHERE pharmacy_id = $1 AND assigned_admin_id = $2
              AND status IN ('open', 'in_progress', 'escalated')
            LIMIT 1
            "#,
        )
        .bind(pharmacy_id)
        .bind(user.user_id)
        .fetch_optional(pool)
        .await?;

        if assigned.is_some() {
            return Ok(PharmacyPermission {
                is_owner: false,
                can_edit_profile: false,
                can_manage_stock: false,
                can_import_stock: false,
                can_manage_pricing: false,
                can_manage_staff: false,
            });
        }
    }

    Err(ApiError::Forbidden(
        "You do not have permission to access this pharmacy record.".to_string(),
    ))
}

pub fn require_super_admin(user: &AuthUser) -> ApiResult<()> {
    if user.is_super_admin() {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "Super Admin privileges required.".to_string(),
        ))
    }
}

pub fn require_support_or_super(user: &AuthUser) -> ApiResult<()> {
    if user.is_support_admin() {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "Admin privileges required.".to_string(),
        ))
    }
}
