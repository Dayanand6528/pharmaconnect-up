use rust_decimal::Decimal;

use crate::error::ValidationIssue;

pub const ALLOWED_CATEGORIES: &[&str] = &[
    "standalone_retail",
    "hospital_inpatient",
    "nursing_home",
    "clinic_dispensary",
    "custom",
];

pub const ALLOWED_AVAILABILITY: &[&str] = &[
    "in_stock",
    "out_of_stock",
    "temporarily_unavailable",
    "not_published",
];

pub const ALLOWED_UPLOAD_EXTENSIONS: &[&str] = &["pdf", "jpg", "jpeg", "png", "webp", "csv", "xlsx"];

pub fn is_valid_pincode(pin: &str) -> bool {
    let bytes = pin.as_bytes();
    bytes.len() == 6 && (b'1'..=b'9').contains(&bytes[0]) && bytes.iter().all(|b| b.is_ascii_digit())
}

pub fn is_valid_email(email: &str) -> bool {
    let e = email.trim();
    if e.len() < 5 || e.len() > 254 || e.contains(' ') {
        return false;
    }
    match e.split_once('@') {
        Some((local, domain)) => !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.'),
        None => false,
    }
}

pub fn is_non_negative_decimal(val: Option<Decimal>) -> bool {
    match val {
        Some(v) => v >= Decimal::ZERO,
        None => true,
    }
}

pub fn normalize_availability(raw: &str) -> Result<String, String> {
    let clean = raw.trim().to_lowercase().replace([' ', '-'], "_");
    match clean.as_str() {
        "in_stock" | "instock" | "available" | "yes" => Ok("in_stock".to_string()),
        "out_of_stock" | "outofstock" | "no" | "unavailable" => Ok("out_of_stock".to_string()),
        "temporarily_unavailable" | "temp_unavailable" | "temporary_unavailable" | "pending" => {
            Ok("temporarily_unavailable".to_string())
        }
        "not_published" | "draft" | "hidden" => Ok("not_published".to_string()),
        _ => Err(format!(
            "Unrecognized availability value '{}'. Use: in_stock, out_of_stock, temporarily_unavailable, or not_published.",
            raw
        )),
    }
}

pub fn validate_non_empty(issues: &mut Vec<ValidationIssue>, field: &str, value: &str, min: usize, max: usize) {
    let len = value.trim().chars().count();
    if len < min || len > max {
        issues.push(ValidationIssue {
            field: field.to_string(),
            message: format!("Must be between {} and {} characters.", min, max),
        });
    }
}

pub fn validate_safe_filename(filename: &str) -> Result<String, String> {
    let base = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(filename)
        .trim();
    if base.is_empty() || base.contains("..") {
        return Err("Invalid filename".to_string());
    }
    let ext = base
        .rsplit('.')
        .next()
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    if !ALLOWED_UPLOAD_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!("Unsupported file extension '.{}'", ext));
    }
    Ok(ext)
}

/// Checks file magic bytes match claimed upload extension for safe uploads.
pub fn validate_file_magic(ext: &str, bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    match ext {
        "pdf" => bytes.starts_with(b"%PDF-"),
        "png" => bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]),
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "webp" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "xlsx" => bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]),
        "csv" => std::str::from_utf8(bytes).is_ok(),
        _ => false,
    }
}
