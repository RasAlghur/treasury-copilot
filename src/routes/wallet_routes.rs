// src/routes/wallet_routes.rs
use axum::{
    routing::{get, post},
    Router,
};
use sqlx::MySqlPool;

use crate::handlers::wallet_handler::{
    create_wallet_handler,
    get_wallet_by_id_handler,
    list_wallets_handler,
};

pub fn wallet_routes(pool: MySqlPool) -> Router {
    Router::new()
        .route("/wallets", post(create_wallet_handler).get(list_wallets_handler))
        .route("/wallets/{id}", get(get_wallet_by_id_handler))
        .with_state(pool)
}