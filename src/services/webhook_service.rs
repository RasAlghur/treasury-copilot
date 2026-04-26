use anyhow::{anyhow, Result};
use serde_json::Value;
use sqlx::MySqlPool;
use std::collections::HashSet;

use crate::{
    models::wallet::Wallet,
    services::{
        transaction_service::insert_parsed_transaction,
        wallet_service::list_wallets,
    },
};

pub async fn insert_webhook_event(
    pool: &MySqlPool,
    source: &str,
    payload: &str,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        INSERT INTO webhook_events (source, payload)
        VALUES (?, ?)
        "#,
    )
    .bind(source)
    .bind(payload)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

#[derive(Debug, Default)]
struct TransferSummary {
    amount: Option<f64>,
    from_address: Option<String>,
    to_address: Option<String>,
    token: Option<String>,
}

pub async fn process_helius_webhook_payload(
    pool: &MySqlPool,
    payload: &Value,
) -> Result<usize> {
    let items = payload
        .as_array()
        .ok_or_else(|| anyhow!("expected Helius payload to be an array"))?;

    let mut inserted_count = 0usize;

    for item in items {
        if process_helius_webhook_item(pool, item).await? {
            inserted_count += 1;
        }
    }

    Ok(inserted_count)
}

async fn process_helius_webhook_item(pool: &MySqlPool, item: &Value) -> Result<bool> {
    let signature = item
        .get("signature")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("missing signature"))?;

    let tx_type = item.get("type").and_then(|v| v.as_str()).map(|s| s.to_string());
    let source = item.get("source").and_then(|v| v.as_str()).map(|s| s.to_string());
    let description = item
        .get("description")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let timestamp = item.get("timestamp").and_then(|v| v.as_i64());

    let wallets = list_wallets(pool).await?;
    let watched_wallet = find_matching_wallet(&wallets, item);

    let Some(wallet) = watched_wallet else {
        return Ok(false);
    };

    let transfer = choose_primary_transfer(item, &wallet.address);

    let inserted = insert_parsed_transaction(
        pool,
        wallet.id,
        signature,
        transfer.amount,
        transfer.from_address.as_deref(),
        transfer.to_address.as_deref(),
        transfer.token.as_deref(),
        timestamp,
        tx_type.as_deref(),
        source.as_deref(),
        description.as_deref(),
    )
    .await?;

    Ok(inserted)
}

fn find_matching_wallet<'a>(wallets: &'a [Wallet], item: &Value) -> Option<&'a Wallet> {
    let addresses = collect_candidate_addresses(item);

    wallets
        .iter()
        .find(|wallet| addresses.contains(&wallet.address))
}

fn collect_candidate_addresses(item: &Value) -> HashSet<String> {
    let mut addresses = HashSet::new();

    if let Some(fee_payer) = item.get("feePayer").and_then(|v| v.as_str()) {
        addresses.insert(fee_payer.to_string());
    }

    if let Some(native_transfers) = item.get("nativeTransfers").and_then(|v| v.as_array()) {
        for transfer in native_transfers {
            if let Some(from) = transfer.get("fromUserAccount").and_then(|v| v.as_str()) {
                addresses.insert(from.to_string());
            }
            if let Some(to) = transfer.get("toUserAccount").and_then(|v| v.as_str()) {
                addresses.insert(to.to_string());
            }
        }
    }

    if let Some(token_transfers) = item.get("tokenTransfers").and_then(|v| v.as_array()) {
        for transfer in token_transfers {
            if let Some(from) = transfer.get("fromUserAccount").and_then(|v| v.as_str()) {
                addresses.insert(from.to_string());
            }
            if let Some(to) = transfer.get("toUserAccount").and_then(|v| v.as_str()) {
                addresses.insert(to.to_string());
            }
            if let Some(from) = transfer.get("fromTokenAccount").and_then(|v| v.as_str()) {
                addresses.insert(from.to_string());
            }
            if let Some(to) = transfer.get("toTokenAccount").and_then(|v| v.as_str()) {
                addresses.insert(to.to_string());
            }
        }
    }

    if let Some(account_data) = item.get("accountData").and_then(|v| v.as_array()) {
        for entry in account_data {
            if let Some(account) = entry.get("account").and_then(|v| v.as_str()) {
                addresses.insert(account.to_string());
            }
            if let Some(user_account) = entry.get("userAccount").and_then(|v| v.as_str()) {
                addresses.insert(user_account.to_string());
            }
        }
    }

    addresses
}

fn choose_primary_transfer(item: &Value, watched_address: &str) -> TransferSummary {
    if let Some(token_transfer) = find_matching_token_transfer(item, watched_address) {
        return token_transfer;
    }

    if let Some(native_transfer) = find_matching_native_transfer(item, watched_address) {
        return native_transfer;
    }

    if let Some(token_transfer) = first_token_transfer(item) {
        return token_transfer;
    }

    if let Some(native_transfer) = first_native_transfer(item) {
        return native_transfer;
    }

    TransferSummary::default()
}

fn find_matching_token_transfer(item: &Value, watched_address: &str) -> Option<TransferSummary> {
    let transfers = item.get("tokenTransfers")?.as_array()?;

    for transfer in transfers {
        let from_user = transfer.get("fromUserAccount").and_then(|v| v.as_str());
        let to_user = transfer.get("toUserAccount").and_then(|v| v.as_str());

        if from_user == Some(watched_address) || to_user == Some(watched_address) {
            let amount = transfer.get("tokenAmount").and_then(|v| v.as_f64());
            let from_address = from_user.map(|s| s.to_string());
            let to_address = to_user.map(|s| s.to_string());
            let token = transfer.get("mint").and_then(|v| v.as_str()).map(normalize_token);

            return Some(TransferSummary {
                amount,
                from_address,
                to_address,
                token,
            });
        }
    }

    None
}

fn first_token_transfer(item: &Value) -> Option<TransferSummary> {
    let transfers = item.get("tokenTransfers")?.as_array()?;
    let transfer = transfers.first()?;

    Some(TransferSummary {
        amount: transfer.get("tokenAmount").and_then(|v| v.as_f64()),
        from_address: transfer.get("fromUserAccount").and_then(|v| v.as_str()).map(|s| s.to_string()),
        to_address: transfer.get("toUserAccount").and_then(|v| v.as_str()).map(|s| s.to_string()),
        token: transfer.get("mint").and_then(|v| v.as_str()).map(normalize_token),
    })
}

fn find_matching_native_transfer(item: &Value, watched_address: &str) -> Option<TransferSummary> {
    let transfers = item.get("nativeTransfers")?.as_array()?;

    for transfer in transfers {
        let from_user = transfer.get("fromUserAccount").and_then(|v| v.as_str());
        let to_user = transfer.get("toUserAccount").and_then(|v| v.as_str());

        if from_user == Some(watched_address) || to_user == Some(watched_address) {
            return Some(TransferSummary {
                amount: transfer
                    .get("amount")
                    .and_then(|v| v.as_f64())
                    .map(|lamports| lamports / 1_000_000_000.0),
                from_address: from_user.map(|s| s.to_string()),
                to_address: to_user.map(|s| s.to_string()),
                token: Some("SOL".to_string()),
            });
        }
    }

    None
}

fn first_native_transfer(item: &Value) -> Option<TransferSummary> {
    let transfers = item.get("nativeTransfers")?.as_array()?;
    let transfer = transfers.first()?;

    Some(TransferSummary {
        amount: transfer
            .get("amount")
            .and_then(|v| v.as_f64())
            .map(|lamports| lamports / 1_000_000_000.0),
        from_address: transfer.get("fromUserAccount").and_then(|v| v.as_str()).map(|s| s.to_string()),
        to_address: transfer.get("toUserAccount").and_then(|v| v.as_str()).map(|s| s.to_string()),
        token: Some("SOL".to_string()),
    })
}

fn normalize_token(mint: &str) -> String {
    if mint == "So11111111111111111111111111111111111111112" {
        "SOL".to_string()
    } else {
        mint.to_string()
    }
}