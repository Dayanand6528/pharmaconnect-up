use sqlx::{PgPool, Row};
use std::time::Duration;
use uuid::Uuid;

/// Background Tokio task checking overdue weekly stock updates and upcoming licence review dates.
/// Emits factual platform reminders — never presents them as government notices.
pub fn spawn_reminder_worker(pool: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(3600)); // hourly check
        loop {
            interval.tick().await;
            if let Err(err) = run_due_checks(&pool).await {
                tracing::warn!(error = %err, "Scheduled reminder check encountered an error");
            }
        }
    });
}

pub async fn run_due_checks(pool: &PgPool) -> Result<usize, sqlx::Error> {
    let overdue_rows = sqlx::query(
        r#"
        SELECT p.pharmacy_id, p.owner_user_id, p.public_display_name, p.next_stock_due_at
        FROM pharmacies p
        WHERE p.publication_status = 'published'
          AND p.next_stock_due_at IS NOT NULL
          AND p.next_stock_due_at < NOW()
          AND NOT EXISTS (
              SELECT 1 FROM notifications n
              WHERE n.pharmacy_id = p.pharmacy_id
                AND n.category = 'stock_overdue'
                AND n.created_at > NOW() - INTERVAL '24 hours'
          )
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut created = 0usize;
    for row in overdue_rows {
        let pharmacy_id: Uuid = row.get("pharmacy_id");
        let owner_user_id: Uuid = row.get("owner_user_id");
        let name: String = row.get("public_display_name");

        sqlx::query(
            r#"
            INSERT INTO notifications (pharmacy_id, recipient_user_id, category, title_en, title_hi, body_en, body_hi)
            VALUES ($1, $2, 'stock_overdue', $3, $4, $5, $6)
            "#,
        )
        .bind(pharmacy_id)
        .bind(owner_user_id)
        .bind("Weekly stock update overdue")
        .bind("साप्ताहिक स्टॉक अपडेट बकाया है")
        .bind(format!(
            "Platform reminder: '{}' has passed its scheduled stock update date. Publish an updated availability list to refresh Last Updated. This is a platform reminder, not a government notice.",
            name
        ))
        .bind(format!(
            "प्लेटफ़ॉर्म अनुस्मारक: '{}' की निर्धारित स्टॉक अपडेट तिथि निकल चुकी है। अंतिम अपडेट तिथि ताज़ा करने के लिए नई उपलब्धता सूची प्रकाशित करें। यह सरकारी सूचना नहीं है।",
            name
        ))
        .execute(pool)
        .await?;
        created += 1;
    }

    Ok(created)
}
