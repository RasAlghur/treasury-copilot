// src/models/wallet.rs
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct CreateWallet {
    pub address: String,
}

#[derive(Serialize)]
pub struct Wallet {
    pub id: i64,
    pub address: String,
}