mod api;
mod core;
mod services;

use axum::http::{Method, header};
use core::{config::AppConfig, http_client::HttpClient, state::AppState};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    let config = AppConfig::load().expect("failed to load configuration");

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| config.rust_log.clone().into());

    let registry = tracing_subscriber::registry().with(env_filter);

    if config.rust_log_style.eq_ignore_ascii_case("json") {
        registry
            .with(tracing_subscriber::fmt::layer().json())
            .init();
    } else {
        registry.with(tracing_subscriber::fmt::layer()).init();
    }

    tracing::info!(?config, "starting Quotovault server");

    let db_pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&db_pool)
        .await
        .expect("PostgreSQL health ping failed");

    tracing::info!("connected to PostgreSQL successfully");

    let http_client = HttpClient::new(10, format!("{}/{}", config.app_name, config.app_version))
        .expect("failed to initialize HTTP client");

    let state = AppState::new(config.clone(), http_client, db_pool);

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