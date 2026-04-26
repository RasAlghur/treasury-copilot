use sqlx::{MySqlPool, Row};

use crate::models::transaction::Transaction;

pub async fn insert_signature_if_new(
    pool: &MySqlPool,
    wallet_id: i64,
    signature: &str,
    block_time: Option<i64>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        INSERT IGNORE INTO transactions (wallet_id, signature, `timestamp`)
        VALUES (?, ?, COALESCE(FROM_UNIXTIME(?), NOW()))
        "#,
    )
    .bind(wallet_id)
    .bind(signature)
    .bind(block_time)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn insert_parsed_transaction(
    pool: &MySqlPool,
    wallet_id: i64,
    signature: &str,
    amount: Option<f64>,
    from_address: Option<&str>,
    to_address: Option<&str>,
    token: Option<&str>,
    timestamp: Option<i64>,
    tx_type: Option<&str>,
    source: Option<&str>,
    description: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        INSERT IGNORE INTO transactions
            (wallet_id, signature, amount, from_address, to_address, token, `timestamp`, tx_type, source, description)
        VALUES
            (?, ?, ?, ?, ?, ?, COALESCE(FROM_UNIXTIME(?), NOW()), ?, ?, ?)
        "#,
    )
    .bind(wallet_id)
    .bind(signature)
    .bind(amount)
    .bind(from_address)
    .bind(to_address)
    .bind(token)
    .bind(timestamp)
    .bind(tx_type)
    .bind(source)
    .bind(description)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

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
            tx_type,
            source,
            description,
            DATE_FORMAT(`timestamp`, '%Y-%m-%d %H:%i:%s') AS timestamp,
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
            tx_type: row.try_get::<Option<String>, _>("tx_type")?,
            source: row.try_get::<Option<String>, _>("source")?,
            description: row.try_get::<Option<String>, _>("description")?,
            timestamp: row.try_get::<Option<String>, _>("timestamp")?,
            created_at: row.try_get::<Option<String>, _>("created_at")?,
        });
    }

    Ok(transactions)
}