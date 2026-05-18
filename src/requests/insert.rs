use std::sync::Arc;
use crate::db::Db;
use crate::error::AppError;
use chrono::Utc;
use uuid::{Uuid, Timestamp, NoContext};

pub async fn insert_user(
    pool: &Arc<Db>,
    email: &str,
    password_hash: &str,
) -> Result<(), AppError> {
    let now = Utc::now();
    let ts = Timestamp::from_unix(
        NoContext,
        now.timestamp() as u64,
        now.timestamp_subsec_nanos(),
    );
    let id = Uuid::new_v7(ts).to_string();

    sqlx::query(
        "INSERT INTO users (id, email, password_hash, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(email)
    .bind(password_hash)
    .bind(now.to_rfc3339())
    .execute(&**pool)
    .await?;

    Ok(())
}