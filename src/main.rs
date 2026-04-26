// src/main.rs
use axum::{routing::get, Router};
use dotenvy::dotenv;
use std::{env, net::SocketAddr};

mod db;
mod handlers;
mod models;
mod routes;
mod services;
mod utils;

use db::init_db;
use routes::transaction_routes::transaction_routes;
use routes::wallet_routes::wallet_routes;
use routes::webhook_routes::webhook_routes;
use services::watcher_manager::run_wallet_watchers;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let pool = init_db().await;

    let app = Router::new()
        .route("/", get(|| async { "Treasury Copilot Running" }))
        .merge(wallet_routes(pool.clone()))
        .merge(transaction_routes(pool.clone()))
        .merge(webhook_routes(pool.clone())); 

    let watcher_pool = pool.clone();
    tokio::spawn(async move {
        run_wallet_watchers(watcher_pool).await;
    });

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    println!("Server running on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server failed");
}