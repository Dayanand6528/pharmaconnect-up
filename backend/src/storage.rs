use chrono::{Duration, Utc};
use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};
use tokio::fs;
use uuid::Uuid;

use crate::{
    config::AppConfig,
    error::{ApiError, ApiResult},
    validation::{validate_file_magic, validate_safe_filename},
};

/// Saves private evidence file safely under tenant-scoped folder.
/// Returns a relative storage key (NEVER a public URL).
pub async fn save_private_upload(
    config: &AppConfig,
    pharmacy_id: Uuid,
    category: &str,
    original_filename: &str,
    bytes: &[u8],
) -> ApiResult<String> {
    if bytes.len() > config.max_upload_bytes {
        return Err(ApiError::PayloadTooLarge(format!(
            "File exceeds maximum allowed size of {} bytes.",
            config.max_upload_bytes
        )));
    }
    let ext = validate_safe_filename(original_filename).map_err(ApiError::BadRequest)?;
    if !validate_file_magic(&ext, bytes) {
        return Err(ApiError::BadRequest(
            "File content does not match its declared type.".to_string(),
        ));
    }

    let safe_cat = category
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hex::encode(&hasher.finalize()[..6]);
    let file_key = format!(
        "private/{}/{}/{}-{}.{}",
        pharmacy_id,
        safe_cat,
        Uuid::new_v4(),
        digest,
        ext
    );

    let full_path = safe_join(&config.local_storage_dir, &file_key)?;
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent)
            .await
            .map_err(|e| ApiError::Internal(format!("Storage mkdir failed: {}", e)))?;
    }
    fs::write(&full_path, bytes)
        .await
        .map_err(|e| ApiError::Internal(format!("Storage write failed: {}", e)))?;

    Ok(file_key)
}

/// Generates a short-lived signed token for authorized private document download.
pub fn generate_signed_token(storage_key: &str, secret: &str, ttl_seconds: u64) -> (String, i64) {
    let exp = (Utc::now() + Duration::seconds(ttl_seconds as i64)).timestamp();
    let payload = format!("{}:{}", storage_key, exp);
    let sig = sign_payload(&payload, secret);
    (sig, exp)
}

pub fn verify_signed_token(storage_key: &str, exp: i64, sig: &str, secret: &str) -> bool {
    if Utc::now().timestamp() > exp {
        return false;
    }
    let payload = format!("{}:{}", storage_key, exp);
    let expected = sign_payload(&payload, secret);
    constant_time_eq(expected.as_bytes(), sig.as_bytes())
}

pub async fn read_private_file(config: &AppConfig, storage_key: &str) -> ApiResult<Vec<u8>> {
    if !storage_key.starts_with("private/") {
        return Err(ApiError::Forbidden("Invalid storage key scope.".to_string()));
    }
    let full_path = safe_join(&config.local_storage_dir, storage_key)?;
    fs::read(&full_path)
        .await
        .map_err(|_| ApiError::NotFound("Stored file not found.".to_string()))
}

fn sign_payload(payload: &str, secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(b":");
    hasher.update(payload.as_bytes());
    hex::encode(hasher.finalize())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn safe_join(base: &str, rel: &str) -> ApiResult<PathBuf> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err(ApiError::BadRequest("Absolute paths are not allowed.".to_string()));
    }
    for comp in rel_path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(ApiError::BadRequest("Path traversal rejected.".to_string()));
        }
    }
    Ok(Path::new(base).join(rel_path))
}
