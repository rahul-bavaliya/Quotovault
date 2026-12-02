mod core;

use axum::{routing::get, Json, Router};
use core::config::AppConfig;
use serde::Serialize;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: String,
    version: String,
    environment: String,
}

async fn health_check(
    axum::extract::State(config): axum::extract::State<AppConfig>,
) -> Json<HealthResponse> {
    tracing::info!("GET /health called");
    Json(HealthResponse {
        status: "ok",
        service: config.app_name,
        version: config.app_version,
        environment: config.app_env.to_string(),
    })
}

#[tokio::main]
async fn main() {
    let config = AppConfig::load().expect("failed to load configuration");

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| config.rust_log.clone().into());

    let registry = tracing_subscriber::registry().with(env_filter);

    if config.rust_log_style.eq_ignore_ascii_case("json") {
        registry.with(tracing_subscriber::fmt::layer().json()).init();
    } else {
        registry.with(tracing_subscriber::fmt::layer()).init();
    }

    tracing::info!(?config, "loaded application config");

    let api_health_path = format!("{}/health", config.api_base_path.trim_end_matches('/'));

    let app = Router::new()
        .route("/health", get(health_check))
        .route(&api_health_path, get(health_check))
        .layer(TraceLayer::new_for_http())
        .with_state(config.clone());

    let addr = config.socket_addr().expect("invalid socket address");
    tracing::info!("listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("axum server failed");
}