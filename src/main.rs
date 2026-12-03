// 
// src/main.rs

mod api;
mod core;
mod services;

use axum::http::{Method, header};
use core::{config::AppConfig, db::DbClient, http_client::HttpClient, state::AppState, telemetry_logging};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

#[tokio::main]
async fn main() {
    let config = AppConfig::load().expect("failed to load configuration");
    telemetry_logging::init(&config);

    tracing::info!(?config, "starting Quotovault server");

    let db = DbClient::connect(&config)
        .await
        .expect("failed to initialize PostgreSQL client");

    let http_client = HttpClient::new(10, format!("{}/{}", config.app_name, config.app_version))
        .expect("failed to initialize HTTP client");

    let state = AppState::new(config.clone(), http_client, db);

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION]);

    let app = api::router(&config.api_base_path)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let addr = config.socket_addr().expect("invalid socket address");
    tracing::info!("listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("axum server failed");
}