// API modules for the application
// /src/api.rs

pub mod health;
pub mod vin;

use crate::{
    core::{error::AppError, state::AppState},
    services::nhtsa_vin_decode::{DecodedVinRecord, VinDecodeResult},
};
use axum::Router;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        health::health_check,
        vin::decode_vin_handler,
    ),
    components(
        schemas(
            health::HealthResponse,
            vin::VinDecodeQuery,
            DecodedVinRecord,
            VinDecodeResult,
        )
    ),
    tags(
        (name = "Health", description = "Service health endpoints"),
        (name = "VIN", description = "NHTSA VIN decoding endpoints")
    ),
    info(
        title = "Quotovault API",
        version = "0.1.0",
        description = "Service Management Software API"
    )
)]
pub struct ApiDoc;

pub fn router(api_base_path: &str) -> Router<AppState> {
    let base = api_base_path.trim_end_matches('/');

    Router::new()
        // Root health check for load balancers / probes
        .merge(health::routes())
        // Versioned API routes (e.g. /api/v1/health, /api/v1/vin/{vin})
        .nest(base, health::routes().merge(vin::routes()))
        // Interactive Swagger UI & OpenAPI JSON spec
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        // JSON 404 fallback for unknown routes
        .fallback(|| async { AppError::NotFound("route not found".to_string()) })
}
