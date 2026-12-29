use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use crate::{db::ping_db, AppState};

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "pharmaconnect-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match ping_db(&state.pool).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({
                "status": "ready",
                "database": "connected",
                "cache_entries": state.cache.len().await
            })),
        ),
        Err(err) => {
            tracing::error!(error = %err, "Readiness check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "not_ready",
                    "database": "disconnected"
                })),
            )
        }
    }
}
