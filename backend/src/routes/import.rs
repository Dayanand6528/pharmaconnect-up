use axum::{
    extract::{Multipart, Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use calamine::{open_workbook_auto_from_rs, Data, Reader};
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::Row;
use std::{collections::HashSet, io::Cursor, str::FromStr};
use uuid::Uuid;

use crate::{
    audit::record_audit,
    auth::{authenticate_request, require_pharmacy_access},
    error::{ApiError, ApiResult},
    validation::{normalize_availability, validate_safe_filename},
    AppState,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedStockRow {
    pub row_number: usize,
    pub medicine_name: String,
    pub brand_name: Option<String>,
    pub generic_name: Option<String>,
    pub composition: Option<String>,
    pub strength: Option<String>,
    pub dosage_form: Option<String>,
    pub pack_size: Option<String>,
    pub manufacturer: Option<String>,
    pub availability_status: String,
    pub mrp_amount: Option<Decimal>,
    pub private_quantity: Option<i32>,
    pub public_visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowError {
    pub row_number: usize,
    pub field: String,
    pub message: String,
}

/// Uploads CSV or XLSX, parses and validates EVERY row safely into a staging batch.
/// NEVER modifies published inventory during validation or on error!
pub async fn upload_and_validate_stock(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(pharmacy_id): Path<Uuid>,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_import_stock && !perms.can_manage_stock {
        return Err(ApiError::Forbidden("Stock import permission required.".to_string()));
    }

    let mut filename = String::new();
    let mut file_bytes: Vec<u8> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::BadRequest(format!("Multipart upload error: {}", e)))?
    {
        if field.name() == Some("file") {
            filename = field.file_name().unwrap_or("upload.csv").to_string();
            let data = field
                .bytes()
                .await
                .map_err(|e| ApiError::BadRequest(format!("File read error: {}", e)))?;
            if data.len() > state.config.max_upload_bytes {
                return Err(ApiError::PayloadTooLarge("Stock file exceeds upload size limit.".to_string()));
            }
            file_bytes = data.to_vec();
            break;
        }
    }

    if file_bytes.is_empty() {
        return Err(ApiError::BadRequest("No file uploaded under field 'file'.".to_string()));
    }

    let ext = validate_safe_filename(&filename).map_err(ApiError::BadRequest)?;
    if ext != "csv" && ext != "xlsx" {
        return Err(ApiError::BadRequest("Only .csv and .xlsx files are accepted for stock import.".to_string()));
    }

    let raw_rows: Vec<Vec<String>> = if ext == "csv" {
        parse_csv_rows(&file_bytes)?
    } else {
        parse_xlsx_rows(&file_bytes)?
    };

    if raw_rows.len() < 2 {
        return Err(ApiError::BadRequest(
            "File must contain a header row and at least one medicine row.".to_string(),
        ));
    }

    let headers_norm: Vec<String> = raw_rows[0]
        .iter()
        .map(|h| h.trim().to_lowercase().replace([' ', '-'], "_"))
        .collect();

    let (valid_rows, errors, duplicate_count) = validate_stock_matrix(&headers_norm, &raw_rows[1..]);
    let total_rows = raw_rows.len() - 1;
    let status = if errors.is_empty() && !valid_rows.is_empty() {
        "validated"
    } else {
        "failed_validation"
    };

    let preview_json = serde_json::to_value(&valid_rows)
        .map_err(|e| ApiError::Internal(format!("Serialize preview failed: {}", e)))?;
    let errors_json = serde_json::to_value(&errors)
        .map_err(|e| ApiError::Internal(format!("Serialize errors failed: {}", e)))?;

    let batch_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO stock_import_batches
            (pharmacy_id, uploaded_by, source_filename, file_format, status,
             total_rows, valid_rows, error_rows, duplicate_rows, column_mapping, preview_rows, error_report)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        RETURNING batch_id
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(&filename)
    .bind(&ext)
    .bind(status)
    .bind(total_rows as i32)
    .bind(valid_rows.len() as i32)
    .bind(errors.len() as i32)
    .bind(duplicate_count as i32)
    .bind(json!({ "headers": headers_norm }))
    .bind(&preview_json)
    .bind(&errors_json)
    .fetch_one(&state.pool)
    .await?;

    if status == "failed_validation" {
        sqlx::query(
            r#"
            INSERT INTO stock_update_logs (pharmacy_id, actor_user_id, batch_id, action_type, items_affected, summary_note)
            VALUES ($1, $2, $3, 'import_failed', 0, $4)
            "#,
        )
        .bind(pharmacy_id)
        .bind(user.user_id)
        .bind(batch_id)
        .bind(format!("Validation failed with {} error(s); previous published stock preserved.", errors.len()))
        .execute(&state.pool)
        .await?;
    }

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "batch_id": batch_id,
            "status": status,
            "total_rows": total_rows,
            "valid_rows": valid_rows.len(),
            "error_rows": errors.len(),
            "duplicate_rows": duplicate_count,
            "preview": valid_rows.iter().take(50).collect::<Vec<_>>(),
            "errors": errors,
            "note": if status == "failed_validation" {
                "Validation failed. Your previously published medicine list was NOT modified."
            } else {
                "All rows validated. Review preview and confirm Publish to update Last Updated."
            }
        })),
    ))
}

/// Atomically merges a validated staging batch into pharmacy_inventory,
/// records a stock snapshot, updates Last Updated + next due date, and invalidates tenant cache.
pub async fn publish_import_batch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((pharmacy_id, batch_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Value>> {
    let user = authenticate_request(&state.pool, &state.config, &headers).await?;
    let perms = require_pharmacy_access(&state.pool, &user, pharmacy_id).await?;
    if !perms.can_import_stock && !perms.can_manage_stock {
        return Err(ApiError::Forbidden("Stock publish permission required.".to_string()));
    }

    let batch = sqlx::query(
        r#"
        SELECT status, preview_rows, error_rows
        FROM stock_import_batches
        WHERE batch_id = $1 AND pharmacy_id = $2
        LIMIT 1
        "#,
    )
    .bind(batch_id)
    .bind(pharmacy_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::NotFound("Import batch not found.".to_string()))?;

    let status: String = batch.get("status");
    if status != "validated" {
        return Err(ApiError::BadRequest(format!(
            "Cannot publish batch in status '{}'. Only validated batches with zero errors can be published.",
            status
        )));
    }
    let error_rows: i32 = batch.get("error_rows");
    if error_rows > 0 {
        return Err(ApiError::BadRequest(
            "Batch contains validation errors. Previous published list remains untouched.".to_string(),
        ));
    }

    let preview_val: Value = batch.get("preview_rows");
    let rows: Vec<ParsedStockRow> = serde_json::from_value(preview_val)
        .map_err(|e| ApiError::Internal(format!("Invalid staged preview: {}", e)))?;

    let interval_days: i32 = sqlx::query_scalar(
        "SELECT stock_update_interval_days FROM pharmacies WHERE pharmacy_id = $1",
    )
    .bind(pharmacy_id)
    .fetch_one(&state.pool)
    .await?;

    let now = Utc::now();
    let next_due = now + Duration::days(interval_days.max(1) as i64);

    let mut tx = state.pool.begin().await?;
    let mut in_stock_count = 0i32;
    let mut out_of_stock_count = 0i32;
    let mut snapshot_items: Vec<Value> = Vec::with_capacity(rows.len());

    for r in &rows {
        let existing_med: Option<Uuid> = sqlx::query_scalar(
            r#"
            SELECT medicine_id FROM medicines
            WHERE lower(medicine_name) = lower($1)
              AND (pharmacy_id = $2 OR pharmacy_id IS NULL)
            ORDER BY CASE WHEN pharmacy_id = $2 THEN 0 ELSE 1 END
            LIMIT 1
            "#,
        )
        .bind(&r.medicine_name)
        .bind(pharmacy_id)
        .fetch_optional(&mut *tx)
        .await?;

        let medicine_id = match existing_med {
            Some(id) => id,
            None => {
                sqlx::query_scalar(
                    r#"
                    INSERT INTO medicines
                        (pharmacy_id, medicine_name, brand_name, generic_name, composition, strength, dosage_form, pack_size, manufacturer)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                    RETURNING medicine_id
                    "#,
                )
                .bind(pharmacy_id)
                .bind(&r.medicine_name)
                .bind(&r.brand_name)
                .bind(&r.generic_name)
                .bind(&r.composition)
                .bind(&r.strength)
                .bind(&r.dosage_form)
                .bind(&r.pack_size)
                .bind(&r.manufacturer)
                .fetch_one(&mut *tx)
                .await?
            }
        };

        sqlx::query(
            r#"
            INSERT INTO pharmacy_inventory
                (pharmacy_id, medicine_id, availability_status, public_visible, mrp_amount,
                 private_quantity, last_verified_at, last_verified_by, published_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $7, $7)
            ON CONFLICT (pharmacy_id, medicine_id) DO UPDATE SET
                availability_status = EXCLUDED.availability_status,
                public_visible = EXCLUDED.public_visible,
                mrp_amount = COALESCE(EXCLUDED.mrp_amount, pharmacy_inventory.mrp_amount),
                private_quantity = COALESCE(EXCLUDED.private_quantity, pharmacy_inventory.private_quantity),
                last_verified_at = EXCLUDED.last_verified_at,
                last_verified_by = EXCLUDED.last_verified_by,
                published_at = EXCLUDED.published_at,
                updated_at = EXCLUDED.updated_at
            "#,
        )
        .bind(pharmacy_id)
        .bind(medicine_id)
        .bind(&r.availability_status)
        .bind(r.public_visible)
        .bind(r.mrp_amount)
        .bind(r.private_quantity)
        .bind(now)
        .bind(user.user_id)
        .execute(&mut *tx)
        .await?;

        if r.availability_status == "in_stock" {
            in_stock_count += 1;
        } else if r.availability_status == "out_of_stock" {
            out_of_stock_count += 1;
        }
        snapshot_items.push(json!({
            "medicine_name": r.medicine_name,
            "availability_status": r.availability_status
        }));
    }

    sqlx::query(
        "UPDATE stock_import_batches SET status = 'published', published_at = $1 WHERE batch_id = $2",
    )
    .bind(now)
    .bind(batch_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE pharmacies SET last_stock_published_at = $1, next_stock_due_at = $2, updated_at = $1 WHERE pharmacy_id = $3",
    )
    .bind(now)
    .bind(next_due)
    .bind(pharmacy_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO stock_snapshots
            (pharmacy_id, published_by, batch_id, published_at, next_due_at, item_count, in_stock_count, out_of_stock_count, snapshot_data)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(batch_id)
    .bind(now)
    .bind(next_due)
    .bind(rows.len() as i32)
    .bind(in_stock_count)
    .bind(out_of_stock_count)
    .bind(json!(snapshot_items))
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO stock_update_logs
            (pharmacy_id, actor_user_id, batch_id, action_type, items_affected, summary_note, published_at, next_due_at)
        VALUES ($1, $2, $3, 'import_publish', $4, $5, $6, $7)
        "#,
    )
    .bind(pharmacy_id)
    .bind(user.user_id)
    .bind(batch_id)
    .bind(rows.len() as i32)
    .bind(format!("Published {} medicine item(s) via import batch.", rows.len()))
    .bind(now)
    .bind(next_due)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    state.cache.invalidate_pharmacy(pharmacy_id).await;
    record_audit(
        &state.pool,
        Some(pharmacy_id),
        Some(user.user_id),
        Some(user.primary_role()),
        "stock.import_publish",
        "stock_import_batch",
        Some(&batch_id.to_string()),
        None,
        Some(json!({ "items": rows.len(), "next_due_at": next_due })),
        None,
    )
    .await;

    Ok(Json(json!({
        "published": true,
        "items_published": rows.len(),
        "last_stock_published_at": now,
        "next_stock_due_at": next_due
    })))
}

pub fn parse_csv_rows(bytes: &[u8]) -> ApiResult<Vec<Vec<String>>> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes);
    let mut out = Vec::new();
    for result in rdr.records() {
        let rec = result.map_err(|e| ApiError::BadRequest(format!("CSV parse error: {}", e)))?;
        out.push(rec.iter().map(|s| s.trim().to_string()).collect());
    }
    Ok(out)
}

fn parse_xlsx_rows(bytes: &[u8]) -> ApiResult<Vec<Vec<String>>> {
    let cursor = Cursor::new(bytes.to_vec());
    let mut workbook = open_workbook_auto_from_rs(cursor)
        .map_err(|e| ApiError::BadRequest(format!("Invalid XLSX workbook: {}", e)))?;
    let sheet_names = workbook.sheet_names().to_vec();
    let first_sheet = sheet_names
        .first()
        .ok_or_else(|| ApiError::BadRequest("XLSX file has no worksheets.".to_string()))?;
    let range = workbook
        .worksheet_range(first_sheet)
        .map_err(|e| ApiError::BadRequest(format!("Worksheet read error: {}", e)))?;

    let mut out = Vec::new();
    for row in range.rows() {
        let vals: Vec<String> = row
            .iter()
            .map(|c| match c {
                Data::Empty => String::new(),
                Data::String(s) => s.trim().to_string(),
                Data::Int(i) => i.to_string(),
                Data::Float(f) => format!("{}", f),
                Data::Bool(b) => b.to_string(),
                other => other.to_string(),
            })
            .collect();
        out.push(vals);
    }
    Ok(out)
}

pub fn validate_stock_matrix(
    headers: &[String],
    rows: &[Vec<String>],
) -> (Vec<ParsedStockRow>, Vec<RowError>, usize) {
    let idx = |names: &[&str]| -> Option<usize> {
        headers.iter().position(|h| names.contains(&h.as_str()))
    };
    let med_idx = idx(&["medicine_name", "name", "medicine"]);
    let avail_idx = idx(&["availability_status", "availability", "status"]);
    let brand_idx = idx(&["brand_name", "brand"]);
    let generic_idx = idx(&["generic_name", "generic"]);
    let comp_idx = idx(&["composition", "salt", "salt_composition"]);
    let strength_idx = idx(&["strength"]);
    let form_idx = idx(&["dosage_form", "form"]);
    let pack_idx = idx(&["pack_size", "pack"]);
    let mfg_idx = idx(&["manufacturer", "mfg"]);
    let mrp_idx = idx(&["mrp", "mrp_amount"]);
    let qty_idx = idx(&["quantity", "private_quantity", "qty"]);
    let vis_idx = idx(&["public_visible", "visible"]);

    let mut errors = Vec::new();
    let Some(med_col) = med_idx else {
        errors.push(RowError {
            row_number: 1,
            field: "medicine_name".to_string(),
            message: "Missing required column 'medicine_name'.".to_string(),
        });
        return (vec![], errors, 0);
    };
    let Some(avail_col) = avail_idx else {
        errors.push(RowError {
            row_number: 1,
            field: "availability_status".to_string(),
            message: "Missing required column 'availability_status'.".to_string(),
        });
        return (vec![], errors, 0);
    };

    let get_opt = |row: &[String], i: Option<usize>| -> Option<String> {
        i.and_then(|c| row.get(c))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    let mut seen: HashSet<String> = HashSet::new();
    let mut valid_rows = Vec::new();
    let mut duplicates = 0usize;

    for (offset, row) in rows.iter().enumerate() {
        let row_num = offset + 2;
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let med_name = row.get(med_col).map(|s| s.trim().to_string()).unwrap_or_default();
        if med_name.len() < 2 {
            errors.push(RowError {
                row_number: row_num,
                field: "medicine_name".to_string(),
                message: "Medicine name is required (at least 2 characters).".to_string(),
            });
            continue;
        }
        let dedup_key = med_name.to_lowercase();
        if !seen.insert(dedup_key) {
            duplicates += 1;
            errors.push(RowError {
                row_number: row_num,
                field: "medicine_name".to_string(),
                message: format!("Duplicate medicine '{}' detected in file.", med_name),
            });
            continue;
        }

        let avail_raw = row.get(avail_col).map(|s| s.as_str()).unwrap_or("");
        let availability_status = match normalize_availability(avail_raw) {
            Ok(a) => a,
            Err(msg) => {
                errors.push(RowError {
                    row_number: row_num,
                    field: "availability_status".to_string(),
                    message: msg,
                });
                continue;
            }
        };

        let mrp_amount = match get_opt(row, mrp_idx) {
            None => None,
            Some(s) => match Decimal::from_str(&s) {
                Ok(d) if d >= Decimal::ZERO => Some(d),
                _ => {
                    errors.push(RowError {
                        row_number: row_num,
                        field: "mrp_amount".to_string(),
                        message: format!("MRP must be a non-negative number (got '{}').", s),
                    });
                    continue;
                }
            },
        };

        let private_quantity = match get_opt(row, qty_idx) {
            None => None,
            Some(s) => match s.parse::<i32>() {
                Ok(q) if q >= 0 => Some(q),
                _ => {
                    errors.push(RowError {
                        row_number: row_num,
                        field: "private_quantity".to_string(),
                        message: format!("Quantity must be a non-negative integer (got '{}').", s),
                    });
                    continue;
                }
            },
        };

        let public_visible = get_opt(row, vis_idx)
            .map(|v| !matches!(v.to_lowercase().as_str(), "false" | "0" | "no" | "hidden"))
            .unwrap_or(true);

        valid_rows.push(ParsedStockRow {
            row_number: row_num,
            medicine_name: med_name,
            brand_name: get_opt(row, brand_idx),
            generic_name: get_opt(row, generic_idx),
            composition: get_opt(row, comp_idx),
            strength: get_opt(row, strength_idx),
            dosage_form: get_opt(row, form_idx),
            pack_size: get_opt(row, pack_idx),
            manufacturer: get_opt(row, mfg_idx),
            availability_status,
            mrp_amount,
            private_quantity,
            public_visible,
        });
    }

    (valid_rows, errors, duplicates)
}
