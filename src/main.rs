use axum::{extract::{Path, Query}, routing::get, Router};
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "OakTools API\nhttps://oaktools.github.io"
}

async fn health() -> &'static str {
    "yeah bro im up"
}