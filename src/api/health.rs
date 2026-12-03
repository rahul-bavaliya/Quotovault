// Health check endpoint for the API
// /src/api/health.rs

use crate::core::state::AppState;
use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
    pub version: String,
    pub environment: String,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health_check))
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses(
        (status = 200, description = "Service health status", body = HealthResponse)
    )
)]
async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    tracing::info!("GET /health called");
    Json(HealthResponse {
        status: "ok",
        service: state.config.app_name.clone(),
        version: state.config.app_version.clone(),
        environment: state.config.app_env.to_string(),
    })
}
