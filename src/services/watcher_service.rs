// src/services/watcher_service.rs
use sqlx::MySqlPool;
use tokio::time::{sleep, Duration};

use crate::{
    services::{
        transaction_service::insert_signature_if_new,
        wallet_service::{get_last_seen_signature, update_last_seen_signature},
    },
    utils::solana_rpc::get_recent_signatures,
};

pub async fn watch_wallet_transactions(pool: MySqlPool, wallet_id: i64, address: String) {
    let mut last_seen_signature = match get_last_seen_signature(&pool, wallet_id).await {
        Ok(sig) => sig,
        Err(err) => {
            eprintln!("failed to load last seen signature for wallet {}: {}", wallet_id, err);
            None
        }
    };

    loop {
        match get_recent_signatures(&address, 20).await {
            Ok(signatures) => {
                if signatures.is_empty() {
                    sleep(Duration::from_secs(15)).await;
                    continue;
                }

                let newest_signature = signatures[0].signature.clone();

                // First run: seed the marker and skip old history.
                if last_seen_signature.is_none() {
                    if let Err(err) = update_last_seen_signature(
                        &pool,
                        wallet_id,
                        &newest_signature,
                        signatures[0].slot as i64,
                    )
                    .await
                    {
                        eprintln!("failed to seed last seen signature for wallet {}: {}", wallet_id, err);
                    } else {
                        last_seen_signature = Some(newest_signature);
                        println!("seeded last seen signature for wallet_id={}", wallet_id);
                    }

                    sleep(Duration::from_secs(15)).await;
                    continue;
                }

                let marker = last_seen_signature.clone().unwrap();
                let mut new_signatures = Vec::new();

                for sig in signatures {
                    if sig.signature == marker {
                        break;
                    }
                    new_signatures.push(sig);
                }

                if new_signatures.is_empty() {
                    sleep(Duration::from_secs(15)).await;
                    continue;
                }

                for sig in &new_signatures {
                    match insert_signature_if_new(
                        &pool,
                        wallet_id,
                        &sig.signature,
                        sig.block_time,
                    )
                    .await
                    {
                        Ok(true) => {
                            println!("new tx saved: {} for id {}", sig.signature, wallet_id);
                        }
                        Ok(false) => {}
                        Err(err) => {
                            eprintln!("db insert error: {}", err);
                        }
                    }
                }

                if let Some(latest) = new_signatures.first() {
                    if let Err(err) = update_last_seen_signature(
                        &pool,
                        wallet_id,
                        &latest.signature,
                        latest.slot as i64,
                    )
                    .await
                    {
                        eprintln!(
                            "failed to update last seen signature for wallet {}: {}",
                            wallet_id, err
                        );
                    } else {
                        last_seen_signature = Some(latest.signature.clone());
                    }
                }
            }
            Err(err) => {
                eprintln!("rpc error: {}", err);
                sleep(Duration::from_secs(30)).await;
            }
        }

        sleep(Duration::from_secs(15)).await;
    }
}