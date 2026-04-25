// src/handlers/wallet_handler.rs
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sqlx::MySqlPool;

use crate::{
    models::wallet::CreateWallet,
    services::wallet_service::{create_wallet, get_wallet_by_id, list_wallets},
};

pub async fn create_wallet_handler(
    State(pool): State<MySqlPool>,
    Json(payload): Json<CreateWallet>,
) -> Result<Json<serde_json::Value>, String> {
    let id = create_wallet(&pool, payload.address)
        .await
        .map_err(|e| e.to_string())?;

    Ok(Json(serde_json::json!({
        "status": "success",
        "wallet_id": id
    })))
}

pub async fn list_wallets_handler(State(pool): State<MySqlPool>) -> Response {
    match list_wallets(&pool).await {
        Ok(wallets) => (StatusCode::OK, Json(wallets)).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

pub async fn get_wallet_by_id_handler(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> Response {
    match get_wallet_by_id(&pool, id).await {
        Ok(Some(wallet)) => (StatusCode::OK, Json(wallet)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Wallet not found").into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}