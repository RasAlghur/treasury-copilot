use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
use std::{env, sync::OnceLock, time::Duration};
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub struct SignatureInfo {
    pub signature: String,
    pub slot: u64,
    pub block_time: Option<i64>,
}

static HELIUS_CLIENT: OnceLock<Client> = OnceLock::new();

fn helius_url() -> String {
    let key = env::var("HELIUS_API_KEY").expect("HELIUS_API_KEY must be set");
    format!("https://mainnet.helius-rpc.com/?api-key={}", key)
}

fn helius_client() -> &'static Client {
    HELIUS_CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("failed to build helius client")
    })
}

async fn fetch_signatures_once(address: &str, limit: u8) -> Result<Vec<SignatureInfo>> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getSignaturesForAddress",
        "params": [
            address,
            { "limit": limit }
        ]
    });

    let res = helius_client()
        .post(helius_url())
        .json(&body)
        .send()
        .await
        .map_err(|e| anyhow!("helius rpc request failed: {e}"))?;

    let status = res.status();
    let value: serde_json::Value = res
        .json()
        .await
        .map_err(|e| anyhow!("failed to decode helius json: {e}"))?;

    if !status.is_success() {
        return Err(anyhow!("helius rpc error (status {}): {}", status, value));
    }

    if let Some(err) = value.get("error") {
        return Err(anyhow!("helius rpc error (status {}): {}", status, err));
    }

    let result = value
        .get("result")
        .and_then(|r| r.as_array())
        .ok_or_else(|| anyhow!("unexpected helius response: {}", value))?;

    let mut signatures = Vec::new();

    for item in result {
        let sig = item["signature"].as_str().unwrap_or("").to_string();
        if sig.is_empty() {
            continue;
        }

        signatures.push(SignatureInfo {
            signature: sig,
            slot: item["slot"].as_u64().unwrap_or_default(),
            block_time: item["blockTime"].as_i64(),
        });
    }

    Ok(signatures)
}

pub async fn get_recent_signatures(address: &str, limit: u8) -> Result<Vec<SignatureInfo>> {
    let mut last_err: Option<anyhow::Error> = None;

    for attempt in 1..=4 {
        match fetch_signatures_once(address, limit).await {
            Ok(signatures) => return Ok(signatures),
            Err(err) => {
                last_err = Some(err);

                let wait_secs = match attempt {
                    1 => 2,
                    2 => 5,
                    3 => 10,
                    _ => 20,
                };

                sleep(Duration::from_secs(wait_secs)).await;
            }
        }
    }

    Err(last_err.unwrap_or_else(|| anyhow!("unknown helius error")))
}