use serde::Serialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::{ApiError, ApiResult};

/// Default reserved host labels (always rejected even if DB table is empty).
pub const BASE_RESERVED_SLUGS: &[&str] = &[
    "www", "admin", "app", "api", "dashboard", "auth", "mail", "support", "help",
    "billing", "status", "static", "assets", "cdn", "docs", "legal", "privacy", "terms",
    "upfsda", "fsda", "gov", "india", "pharmaconnect",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HostClassification {
    /// Root platform hostname (e.g. PLATFORM_ROOT_DOMAIN or www.PLATFORM_ROOT_DOMAIN)
    PlatformRoot,
    /// Valid candidate subdomain slug under PLATFORM_ROOT_DOMAIN
    Subdomain {
        normalized_host: String,
        slug: String,
    },
    /// External / custom hostname candidate (must match an exact verified tenant_domains row)
    CustomDomain { normalized_host: String },
    /// Malformed, reserved, or injection attempt
    Invalid { reason: String },
}

/// Normalizes an incoming host header value safely:
/// - rejects empty, whitespace, path, query, scheme, `@`, or multi-host characters
/// - strips trailing dot and optional port number
/// - lowercases strictly
pub fn normalize_hostname(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty hostname".to_string());
    }
    if trimmed.len() > 253 {
        return Err("Hostname exceeds 253 characters".to_string());
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('@')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.contains(' ')
        || trimmed.contains(',')
    {
        return Err("Invalid characters in hostname".to_string());
    }

    // Strip trailing dot before/after optional port (handles `host:443.` and `host.:443`)
    let trimmed_no_dot = trimmed.trim_end_matches('.');

    // Strip port if present (IPv4/hostname:port only; IPv6 literals rejected for tenant lookup)
    let without_port = if let Some((h, port)) = trimmed_no_dot.rsplit_once(':') {
        if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
            return Err("Invalid port in hostname".to_string());
        }
        h
    } else {
        trimmed_no_dot
    };

    let normalized = without_port.trim_end_matches('.').to_lowercase();
    if normalized.is_empty() {
        return Err("Empty hostname after normalization".to_string());
    }

    for label in normalized.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err("Invalid DNS label length".to_string());
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err("DNS label cannot start or end with a hyphen".to_string());
        }
        // Allow only strict RFC 1123 characters, plus exact placeholder tokens used before real DNS is configured.
        let is_placeholder_label = label == "platform_root_domain" || label == "custom_domain";
        if !is_placeholder_label
            && !label
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err("DNS label contains disallowed characters".to_string());
        }
    }

    Ok(normalized)
}

/// Validates slug format strictly (lowercase alphanumeric + single hyphens).
pub fn validate_slug_format(slug: &str, min_len: usize, max_len: usize) -> Result<(), String> {
    if slug.len() < min_len || slug.len() > max_len {
        return Err(format!(
            "Slug must be between {} and {} characters",
            min_len, max_len
        ));
    }
    if slug.starts_with('-') || slug.ends_with('-') {
        return Err("Slug cannot start or end with a hyphen".to_string());
    }
    if slug.contains("--") {
        return Err("Slug cannot contain consecutive hyphens".to_string());
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("Slug may contain only lowercase letters, numbers, and hyphens".to_string());
    }
    if BASE_RESERVED_SLUGS.contains(&slug) {
        return Err(format!("Slug '{}' is reserved", slug));
    }
    // Reject obvious government impersonation substrings
    if slug.starts_with("upfsda-") || slug.starts_with("fsda-") || slug.ends_with("-gov-in") {
        return Err("Slug cannot imply government affiliation".to_string());
    }
    Ok(())
}

/// Classifies a normalized hostname relative to the configured PLATFORM_ROOT_DOMAIN.
pub fn classify_host(
    raw_host: &str,
    platform_root_domain: &str,
    allow_dev_localhost: bool,
) -> HostClassification {
    let normalized_host = match normalize_hostname(raw_host) {
        Ok(h) => h,
        Err(reason) => return HostClassification::Invalid { reason },
    };

    let root = platform_root_domain.trim().trim_end_matches('.').to_lowercase();

    if normalized_host == root
        || normalized_host == format!("www.{}", root)
        || (allow_dev_localhost && (normalized_host == "localhost" || normalized_host == "127.0.0.1"))
    {
        return HostClassification::PlatformRoot;
    }

    // Handle dev wildcard subdomain: `<slug>.localhost`
    if allow_dev_localhost {
        if let Some(sub) = normalized_host.strip_suffix(".localhost") {
            let slug = sub.to_string();
            if !slug.contains('.') {
                return match validate_slug_format(&slug, 3, 48) {
                    Ok(()) => HostClassification::Subdomain {
                        normalized_host,
                        slug,
                    },
                    Err(reason) => HostClassification::Invalid { reason },
                };
            }
        }
    }

    let suffix = format!(".{}", root);
    if let Some(sub) = normalized_host.strip_suffix(&suffix) {
        let slug = sub.to_string();
        if slug.contains('.') {
            return HostClassification::Invalid {
                reason: "Nested subdomains are not allowed".to_string(),
            };
        }
        return match validate_slug_format(&slug, 3, 48) {
            Ok(()) => HostClassification::Subdomain {
                normalized_host,
                slug,
            },
            Err(reason) => HostClassification::Invalid { reason },
        };
    }

    // Otherwise treat as custom domain candidate (exact verified DB match required).
    HostClassification::CustomDomain { normalized_host }
}

/// Resolved tenant identity — returned ONLY for active/verified domain mappings
/// AND approved/published pharmacies. Never falls back to another tenant.
#[derive(Debug, Clone)]
pub struct ResolvedTenant {
    pub pharmacy_id: Uuid,
    pub slug: String,
    pub normalized_host: String,
}

pub async fn resolve_published_tenant(
    pool: &PgPool,
    raw_host: &str,
    platform_root_domain: &str,
    allow_dev_localhost: bool,
) -> ApiResult<ResolvedTenant> {
    let classification = classify_host(raw_host, platform_root_domain, allow_dev_localhost);

    match classification {
        HostClassification::PlatformRoot => Err(ApiError::NotFound(
            "Hostname belongs to the platform root, not a tenant pharmacy.".to_string(),
        )),
        HostClassification::Invalid { reason } => Err(ApiError::NotFound(format!(
            "Invalid or unavailable pharmacy hostname: {}",
            reason
        ))),
        HostClassification::CustomDomain { normalized_host } => {
            // Exact verified & active mapping required.
            let row = sqlx::query(
                r#"
                SELECT p.pharmacy_id, p.website_slug
                FROM tenant_domains td
                JOIN pharmacies p ON p.pharmacy_id = td.pharmacy_id
                WHERE td.hostname = $1
                  AND td.domain_type = 'custom'
                  AND td.verification_status = 'verified'
                  AND td.domain_status = 'active'
                  AND p.publication_status = 'published'
                LIMIT 1
                "#,
            )
            .bind(&normalized_host)
            .fetch_optional(pool)
            .await?;

            match row {
                Some(r) => Ok(ResolvedTenant {
                    pharmacy_id: r.get("pharmacy_id"),
                    slug: r.get::<Option<String>, _>("website_slug").unwrap_or_default(),
                    normalized_host,
                }),
                None => Err(ApiError::NotFound(
                    "Pharmacy page not found or unavailable.".to_string(),
                )),
            }
        }
        HostClassification::Subdomain {
            normalized_host,
            slug,
        } => {
            // Check dynamic reserved slugs in DB as well
            let reserved: Option<(String,)> =
                sqlx::query_as("SELECT slug FROM reserved_slugs WHERE slug = $1 LIMIT 1")
                    .bind(&slug)
                    .fetch_optional(pool)
                    .await?;
            if reserved.is_some() {
                return Err(ApiError::NotFound(
                    "This hostname is reserved and not available for a pharmacy page.".to_string(),
                ));
            }

            // Prefer exact verified record in tenant_domains first
            let exact = sqlx::query(
                r#"
                SELECT p.pharmacy_id, p.website_slug
                FROM tenant_domains td
                JOIN pharmacies p ON p.pharmacy_id = td.pharmacy_id
                WHERE td.hostname = $1
                  AND td.verification_status = 'verified'
                  AND td.domain_status = 'active'
                  AND p.publication_status = 'published'
                LIMIT 1
                "#,
            )
            .bind(&normalized_host)
            .fetch_optional(pool)
            .await?;

            if let Some(r) = exact {
                return Ok(ResolvedTenant {
                    pharmacy_id: r.get("pharmacy_id"),
                    slug: r.get::<Option<String>, _>("website_slug").unwrap_or(slug),
                    normalized_host,
                });
            }

            // Otherwise resolve allowed wildcard slug ONLY if active/verified domain exists
            // or pharmacy itself is published with matching website_slug and not suspended.
            let by_slug = sqlx::query(
                r#"
                SELECT p.pharmacy_id, p.website_slug
                FROM pharmacies p
                JOIN tenant_domains td ON td.pharmacy_id = p.pharmacy_id
                WHERE p.website_slug = $1
                  AND p.publication_status = 'published'
                  AND td.domain_type = 'subdomain'
                  AND td.slug = $1
                  AND td.verification_status = 'verified'
                  AND td.domain_status = 'active'
                LIMIT 1
                "#,
            )
            .bind(&slug)
            .fetch_optional(pool)
            .await?;

            match by_slug {
                Some(r) => Ok(ResolvedTenant {
                    pharmacy_id: r.get("pharmacy_id"),
                    slug: r.get::<Option<String>, _>("website_slug").unwrap_or(slug),
                    normalized_host,
                }),
                None => Err(ApiError::NotFound(
                    "Pharmacy page not found, unpublished, or suspended.".to_string(),
                )),
            }
        }
    }
}

pub async fn check_slug_availability(pool: &PgPool, slug: &str) -> ApiResult<(bool, Option<String>)> {
    let normalized = slug.trim().to_lowercase();
    if let Err(reason) = validate_slug_format(&normalized, 3, 48) {
        return Ok((false, Some(reason)));
    }
    let reserved: Option<(String,)> =
        sqlx::query_as("SELECT slug FROM reserved_slugs WHERE slug = $1 LIMIT 1")
            .bind(&normalized)
            .fetch_optional(pool)
            .await?;
    if reserved.is_some() {
        return Ok((false, Some("This slug is reserved by the platform.".to_string())));
    }
    let existing: Option<(Uuid,)> =
        sqlx::query_as("SELECT pharmacy_id FROM pharmacies WHERE website_slug = $1 LIMIT 1")
            .bind(&normalized)
            .fetch_optional(pool)
            .await?;
    if existing.is_some() {
        return Ok((false, Some("This subdomain slug is already taken.".to_string())));
    }
    Ok((true, None))
}
