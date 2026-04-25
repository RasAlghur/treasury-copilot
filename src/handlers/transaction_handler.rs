// src/handlers/transaction_handler.rs
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use sqlx::MySqlPool;

use crate::services::transaction_service::list_transactions_by_wallet_id;

pub async fn get_wallet_transactions_handler(
    State(pool): State<MySqlPool>,
    Path(id): Path<i64>,
) -> Response {
    match list_transactions_by_wallet_id(&pool, id).await {
        Ok(transactions) => (StatusCode::OK, Json(transactions)).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}