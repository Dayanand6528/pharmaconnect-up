use pharmaconnect_api::{
    build_router,
    cache::{RateLimiter, TenantCache},
    config::AppConfig,
    db::create_pool,
    jobs::spawn_reminder_worker,
    AppState,
};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pharmaconnect_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    tracing::info!(
        host = %config.api_host,
        port = config.api_port,
        root_domain = %config.platform_root_domain,
        "Starting PharmaConnect UP Rust Axum API"
    );

    let pool = create_pool(&config)
        .await
        .expect("Failed to connect to PostgreSQL database");

    spawn_reminder_worker(pool.clone());

    let state = AppState {
        pool,
        cache: TenantCache::new(config.cache_ttl_seconds),
        rate_limiter: RateLimiter::new(config.rate_limit_per_minute),
        config: config.clone(),
    };

    let app = build_router(state);
    let addr: SocketAddr = format!("{}:{}", config.api_host, config.api_port)
        .parse()
        .expect("Invalid API_HOST or API_PORT");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    tracing::info!(%addr, "API listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("Shutdown signal received; draining connections");
}
