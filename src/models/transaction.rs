use serde::Serialize;

#[derive(Serialize)]
pub struct Transaction {
    pub id: i64,
    pub wallet_id: i64,
    pub signature: String,
    pub amount: Option<String>,
    pub from_address: Option<String>,
    pub to_address: Option<String>,
    pub token: Option<String>,
    pub tx_type: Option<String>,
    pub source: Option<String>,
    pub description: Option<String>,
    pub timestamp: Option<String>,
    pub created_at: Option<String>,
}