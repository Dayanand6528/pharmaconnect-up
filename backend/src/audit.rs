use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// Appends an immutable audit event. Failures are logged without silently leaking secrets.
#[allow(clippy::too_many_arguments)]
pub async fn record_audit(
    pool: &PgPool,
    pharmacy_id: Option<Uuid>,
    actor_user_id: Option<Uuid>,
    actor_role: Option<&str>,
    action: &str,
    entity_type: &str,
    entity_id: Option<&str>,
    before_json: Option<Value>,
    after_json: Option<Value>,
    reason: Option<&str>,
) {
    let result = sqlx::query(
        r#"
        INSERT INTO audit_logs
            (pharmacy_id, actor_user_id, actor_role, action, entity_type, entity_id, before_json, after_json, reason)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(pharmacy_id)
    .bind(actor_user_id)
    .bind(actor_role)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(before_json)
    .bind(after_json)
    .bind(reason)
    .execute(pool)
    .await;

    if let Err(err) = result {
        tracing::error!(action = action, error = %err, "Failed to write audit log event");
    }
}
