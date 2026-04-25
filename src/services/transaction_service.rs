// src/services/transaction_service.rs
use sqlx::{MySqlPool, Row};

use crate::models::transaction::Transaction;

pub async fn list_transactions_by_wallet_id(
    pool: &MySqlPool,
    wallet_id: i64,
) -> Result<Vec<Transaction>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT
            id,
            wallet_id,
            signature,
            CAST(amount AS CHAR) AS amount,
            from_address,
            to_address,
            token,
            DATE_FORMAT(timestamp, '%Y-%m-%d %H:%i:%s') AS timestamp,
            DATE_FORMAT(created_at, '%Y-%m-%d %H:%i:%s') AS created_at
        FROM transactions
        WHERE wallet_id = ?
        ORDER BY id DESC
        "#,
    )
    .bind(wallet_id)
    .fetch_all(pool)
    .await?;

    let mut transactions = Vec::with_capacity(rows.len());

    for row in rows {
        transactions.push(Transaction {
            id: row.try_get::<i64, _>("id")?,
            wallet_id: row.try_get::<i64, _>("wallet_id")?,
            signature: row.try_get::<String, _>("signature")?,
            amount: row.try_get::<Option<String>, _>("amount")?,
            from_address: row.try_get::<Option<String>, _>("from_address")?,
            to_address: row.try_get::<Option<String>, _>("to_address")?,
            token: row.try_get::<Option<String>, _>("token")?,
            timestamp: row.try_get::<Option<String>, _>("timestamp")?,
            created_at: row.try_get::<Option<String>, _>("created_at")?,
        });
    }

    Ok(transactions)
}

pub async fn insert_signature_if_new(
    pool: &MySqlPool,
    wallet_id: i64,
    signature: &str,
    timestamp: Option<i64>,
) -> Result<bool, sqlx::Error> {
    let existing = sqlx::query("SELECT id FROM transactions WHERE signature = ?")
        .bind(signature)
        .fetch_optional(pool)
        .await?;

    if existing.is_some() {
        return Ok(false);
    }

    sqlx::query(
        r#"
        INSERT INTO transactions (wallet_id, signature, timestamp)
        VALUES (?, ?, FROM_UNIXTIME(?))
        "#,
    )
    .bind(wallet_id)
    .bind(signature)
    .bind(timestamp.unwrap_or(0))
    .execute(pool)
    .await?;

    Ok(true)
}