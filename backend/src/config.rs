use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api_host: String,
    pub api_port: u16,
    pub platform_root_domain: String,
    pub api_base_url: String,
    pub cors_allowed_origins: Vec<String>,
    pub allow_dev_localhost_tenants: bool,
    pub database_url: String,
    pub db_max_connections: u32,
    pub db_min_connections: u32,
    pub supabase_jwt_secret: Option<String>,
    pub dev_jwt_secret: String,
    pub auth_allow_local_dev_tokens: bool,
    pub rate_limit_per_minute: u64,
    pub max_upload_bytes: usize,
    pub cache_ttl_seconds: u64,
    pub default_stock_interval_days: i64,
    pub storage_backend: String,
    pub local_storage_dir: String,
    pub signed_url_ttl_seconds: u64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let platform_root_domain = env::var("PLATFORM_ROOT_DOMAIN")
            .unwrap_or_else(|_| "PLATFORM_ROOT_DOMAIN".to_string())
            .trim()
            .trim_end_matches('.')
            .to_lowercase();

        let cors_raw = env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());
        let cors_allowed_origins = cors_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            api_host: env::var("API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            api_port: env::var("API_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            platform_root_domain,
            api_base_url: env::var("API_BASE_URL")
                .unwrap_or_else(|_| "http://localhost:8080".to_string()),
            cors_allowed_origins,
            allow_dev_localhost_tenants: env_bool("ALLOW_DEV_LOCALHOST_TENANTS", false),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/pharmaconnect_up".to_string()),
            db_max_connections: env::var("DB_MAX_CONNECTIONS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(20),
            db_min_connections: env::var("DB_MIN_CONNECTIONS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2),
            supabase_jwt_secret: env::var("SUPABASE_JWT_SECRET")
                .ok()
                .filter(|s| !s.trim().is_empty() && !s.starts_with("YOUR_")),
            dev_jwt_secret: env::var("DEV_JWT_SECRET")
                .unwrap_or_else(|_| "dev-only-insecure-secret-change-in-production-2026".to_string()),
            auth_allow_local_dev_tokens: env_bool("AUTH_ALLOW_LOCAL_DEV_TOKENS", false),
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(120),
            max_upload_bytes: env::var("MAX_UPLOAD_BYTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5 * 1024 * 1024),
            cache_ttl_seconds: env::var("CACHE_TTL_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            default_stock_interval_days: env::var("DEFAULT_STOCK_UPDATE_INTERVAL_DAYS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(7),
            storage_backend: env::var("STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string()),
            local_storage_dir: env::var("LOCAL_STORAGE_DIR")
                .unwrap_or_else(|_| "./local_storage".to_string()),
            signed_url_ttl_seconds: env::var("SIGNED_URL_TTL_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(300),
        }
    }

    pub fn tenant_public_url(&self, slug: &str) -> String {
        let root_display = if self.platform_root_domain == "platform_root_domain" {
            "PLATFORM_ROOT_DOMAIN".to_string()
        } else {
            self.platform_root_domain.clone()
        };
        format!("https://{}.{}", slug, root_display)
    }

    pub fn active_jwt_secret(&self) -> &str {
        if let Some(ref s) = self.supabase_jwt_secret {
            s.as_str()
        } else {
            self.dev_jwt_secret.as_str()
        }
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    env::var(key)
        .ok()
        .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(default)
}
