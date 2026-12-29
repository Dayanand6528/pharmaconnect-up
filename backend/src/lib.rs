pub mod audit;
pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod error;
pub mod jobs;
pub mod models;
pub mod qr;
pub mod routes;
pub mod storage;
pub mod tenant;
pub mod validation;

use axum::{
    extract::{DefaultBodyLimit, Request, State},
    http::{header, HeaderName, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use std::time::Duration;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use cache::{RateLimiter, TenantCache};
use config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub cache: TenantCache,
    pub rate_limiter: RateLimiter,
}

async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let client_key = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("local-client")
        .to_string();

    if !state.rate_limiter.check(&client_key).await {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many requests. Please wait and retry.",
        )
            .into_response();
    }
    next.run(req).await
}

pub fn build_router(state: AppState) -> Router {
    let allowed_origins: Vec<HeaderValue> = state
        .config
        .cors_allowed_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-tenant-host"),
            HeaderName::from_static("x-request-id"),
        ])
        .allow_credentials(true);

    let max_body = state.config.max_upload_bytes + (512 * 1024);

    let api_v1 = Router::new()
        // Public login-free allowlisted routes
        .route("/public/pharmacy", get(routes::public::get_public_pharmacy_by_host))
        .route("/public/qr.svg", get(routes::public::get_public_qr_svg))
        .route("/public/poster.pdf", get(routes::public::get_public_poster_pdf))
        .route("/public/directory", get(routes::public::list_public_directory))
        .route("/public/slug-check", get(routes::public::check_slug))
        .route("/public/contact", post(routes::public::submit_contact_inquiry))
        // Auth routes
        .route("/auth/register", post(routes::auth_routes::register))
        .route("/auth/login", post(routes::auth_routes::login))
        .route("/auth/me", get(routes::auth_routes::me))
        // Signed private file downloads (never public)
        .route("/private-files", get(routes::owner::download_signed_private_file))
        // Owner / Staff tenant-scoped routes
        .route(
            "/owner/pharmacies",
            get(routes::owner::list_my_pharmacies).post(routes::owner::create_pharmacy),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}",
            get(routes::owner::get_pharmacy_detail),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/licences",
            post(routes::owner::add_licence),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/licences/{licence_id}/evidence",
            post(routes::owner::upload_licence_evidence),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/pharmacists",
            post(routes::owner::add_pharmacist),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/pharmacists/{pharmacist_id}/consent",
            post(routes::owner::record_pharmacist_consent),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/inventory",
            post(routes::owner::upsert_inventory_item),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/inventory/publish",
            post(routes::owner::publish_stock_list),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/imports",
            post(routes::import::upload_and_validate_stock),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/imports/{batch_id}/publish",
            post(routes::import::publish_import_batch),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/pricing",
            post(routes::owner::upsert_hospital_price),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/submit",
            post(routes::owner::submit_for_review),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/history",
            get(routes::owner::get_owner_history_and_checklist),
        )
        .route(
            "/owner/pharmacies/{pharmacy_id}/qr",
            get(routes::owner::get_owner_qr),
        )
        .route("/owner/notifications", get(routes::owner::list_notifications))
        .route("/owner/support", post(routes::owner::create_support_case))
        // Admin routes
        .route("/admin/overview", get(routes::admin::admin_overview))
        .route("/admin/tenants", get(routes::admin::list_all_tenants))
        .route("/admin/applications", get(routes::admin::list_applications))
        .route(
            "/admin/tenants/{pharmacy_id}/decision",
            post(routes::admin::decide_tenant),
        )
        .route(
            "/admin/tenants/{pharmacy_id}/slug",
            post(routes::admin::change_tenant_slug),
        )
        .route("/admin/rules", get(routes::admin::list_rules))
        .route(
            "/admin/rules/{rule_id}/versions",
            post(routes::admin::add_rule_version),
        )
        .route(
            "/admin/reserved-slugs",
            get(routes::admin::list_reserved_slugs).post(routes::admin::add_reserved_slug),
        )
        .route("/admin/audit-logs", get(routes::admin::list_audit_logs))
        .route("/admin/support-cases", get(routes::admin::list_support_cases));

    Router::new()
        .route("/health", get(routes::health::health))
        .route("/ready", get(routes::health::ready))
        .nest("/api/v1", api_v1)
        .layer(middleware::from_fn_with_state(state.clone(), rate_limit_middleware))
        .layer(DefaultBodyLimit::max(max_body))
        .layer(
            ServiceBuilder::new()
                .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
                .layer(PropagateRequestIdLayer::x_request_id())
                .layer(TraceLayer::new_for_http())
                .layer(TimeoutLayer::with_status_code(
                    StatusCode::REQUEST_TIMEOUT,
                    Duration::from_secs(30),
                ))
                .layer(SetResponseHeaderLayer::if_not_present(
                    HeaderName::from_static("x-content-type-options"),
                    HeaderValue::from_static("nosniff"),
                ))
                .layer(SetResponseHeaderLayer::if_not_present(
                    HeaderName::from_static("x-frame-options"),
                    HeaderValue::from_static("DENY"),
                ))
                .layer(SetResponseHeaderLayer::if_not_present(
                    HeaderName::from_static("referrer-policy"),
                    HeaderValue::from_static("strict-origin-when-cross-origin"),
                ))
                .layer(cors),
        )
        .with_state(state)
}
