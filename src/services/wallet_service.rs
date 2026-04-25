// src/services/wallet_service.rs
use sqlx::{MySqlPool, Row};

use crate::models::wallet::Wallet;

pub async fn create_wallet(pool: &MySqlPool, address: String) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        INSERT INTO wallets (address)
        VALUES (?)
        "#,
    )
    .bind(address)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

pub async fn list_wallets(pool: &MySqlPool) -> Result<Vec<Wallet>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT id, address
        FROM wallets
        ORDER BY id DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut wallets = Vec::with_capacity(rows.len());

    for row in rows {
        wallets.push(Wallet {
            id: row.try_get::<i64, _>("id")?,
            address: row.try_get::<String, _>("address")?,
        });
    }

    Ok(wallets)
}

pub async fn get_wallet_by_id(pool: &MySqlPool, id: i64) -> Result<Option<Wallet>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT id, address
        FROM wallets
        WHERE id = ?
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = row {
        Ok(Some(Wallet {
            id: row.try_get::<i64, _>("id")?,
            address: row.try_get::<String, _>("address")?,
        }))
    } else {
        Ok(None)
    }
}

pub async fn get_last_seen_signature(
    pool: &MySqlPool,
    wallet_id: i64,
) -> Result<Option<String>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT last_seen_signature
        FROM wallets
        WHERE id = ?
        LIMIT 1
        "#,
    )
    .bind(wallet_id)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = row {
        Ok(row.try_get::<Option<String>, _>("last_seen_signature")?)
    } else {
        Ok(None)
    }
}

pub async fn update_last_seen_signature(
    pool: &MySqlPool,
    wallet_id: i64,
    signature: &str,
    slot: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE wallets
        SET last_seen_signature = ?, last_seen_slot = ?, last_seen_at = NOW()
        WHERE id = ?
        "#,
    )
    .bind(signature)
    .bind(slot)
    .bind(wallet_id)
    .execute(pool)
    .await?;

    Ok(())
}