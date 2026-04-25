// src/utils/solana_rpc.rs
use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
use std::env;

#[derive(Debug, Clone)]
pub struct SignatureInfo {
    pub signature: String,
    pub slot: u64,
    pub block_time: Option<i64>,
}

fn helius_url() -> String {
    let key = env::var("HELIUS_API_KEY")
        .expect("HELIUS_API_KEY must be set");

    format!("https://mainnet.helius-rpc.com/?api-key={}", key)
}

pub async fn get_recent_signatures(address: &str, limit: u8) -> Result<Vec<SignatureInfo>> {
    let client = Client::builder()
    .timeout(std::time::Duration::from_secs(10))
    .build()?;

    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getSignaturesForAddress",
        "params": [
            address,
            {
                "limit": limit
            }
        ]
    });

    let res = client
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

    // Handle RPC error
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

        let slot = item["slot"].as_u64().unwrap_or_default();
        let block_time = item["blockTime"].as_i64();

        signatures.push(SignatureInfo {
            signature: sig,
            slot,
            block_time,
        });
    }

    Ok(signatures)
}