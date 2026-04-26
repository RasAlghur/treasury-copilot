use std::{collections::HashSet, env, sync::Arc};

use sqlx::MySqlPool;
use tokio::{
    sync::Mutex,
    time::{sleep, Duration},
};

use crate::{
    services::{wallet_service::list_wallets, watcher_service::watch_wallet_transactions},
};

pub async fn run_wallet_watchers(pool: MySqlPool) {
    let active_wallets: Arc<Mutex<HashSet<i64>>> = Arc::new(Mutex::new(HashSet::new()));
    let target_wallet_id = env::var("TARGET_WALLET_ID")
        .ok()
        .and_then(|v| v.parse::<i64>().ok());

    loop {
        match list_wallets(&pool).await {
            Ok(wallets) => {
                for wallet in wallets {
                    if let Some(target_id) = target_wallet_id {
                        if wallet.id != target_id {
                            continue;
                        }
                    }

                    let mut active = active_wallets.lock().await;
                    if active.contains(&wallet.id) {
                        continue;
                    }

                    active.insert(wallet.id);

                    let watcher_pool = pool.clone();
                    let address = wallet.address.clone();
                    let wallet_id = wallet.id;

                    tokio::spawn(async move {
                        watch_wallet_transactions(watcher_pool, wallet_id, address).await;
                    });

                    println!("Started watcher for wallet_id={}", wallet_id);

                    if target_wallet_id.is_some() {
                        break;
                    }
                }
            }
            Err(err) => {
                eprintln!("Failed to load wallets: {}", err);
            }
        }

        sleep(Duration::from_secs(30)).await;
    }
}