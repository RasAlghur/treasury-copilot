// src/routes/transaction_routes.rs
use axum::{routing::get, Router};
use sqlx::MySqlPool;

use crate::handlers::transaction_handler::get_wallet_transactions_handler;

pub fn transaction_routes(pool: MySqlPool) -> Router {
    Router::new()
        .route(
            "/wallets/{id}/transactions",
            get(get_wallet_transactions_handler),
        )
        .with_state(pool)
}