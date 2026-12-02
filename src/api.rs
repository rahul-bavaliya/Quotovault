// API modules for the application
// /src/api.rs

pub mod health;

use crate::core::{error::AppError, state::AppState};
use axum::Router;

pub mod vin;

pub fn router(api_base_path: &str) -> Router<AppState> {
    let base = api_base_path.trim_end_matches('/');

    Router::new()
        // Root health check for load balancers / Docker probes
        .merge(health::routes())
        // Versioned API routes (e.g. /api/v1/health, /api/v1/vin/{vin})
        .nest(base, health::routes().merge(vin::routes()))
        // JSON 404 fallback for unknown routes
        .fallback(|| async { AppError::NotFound("route not found".to_string()) })
}
