use crate::{
    core::{error::AppError, state::AppState},
    services::nhtsa_vin_decode::{NhtsaError, VinDecodeResult, decode_vin},
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct VinDecodeQuery {
    pub model_year: Option<u16>,
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/vin/{vin}", get(decode_vin_handler))
}

#[utoipa::path(
    get,
    path = "/api/v1/vin/{vin}",
    tag = "VIN",
    params(
        ("vin" = String, Path, description = "Vehicle Identification Number"),
        ("model_year" = Option<u16>, Query, description = "Optional model year override")
    ),
    responses(
        (status = 200, description = "Decoded VIN vehicle data", body = VinDecodeResult),
        (status = 400, description = "Invalid VIN parameter"),
        (status = 404, description = "No VIN decode results found")
    )
)]
async fn decode_vin_handler(
    State(state): State<AppState>,
    Path(vin): Path<String>,
    Query(query): Query<VinDecodeQuery>,
) -> Result<Json<VinDecodeResult>, AppError> {
    let trimmed = vin.trim();
    if trimmed.is_empty() || trimmed.len() > 25 {
        return Err(AppError::BadRequest("invalid VIN parameter".to_string()));
    }

    match decode_vin(
        &state.http_client,
        &state.config.nhtsa_api_base_url,
        &state.config.nhtsa_vin_decode_endpoint,
        trimmed,
        query.model_year,
    )
    .await
    {
        Ok(result) => Ok(Json(result)),
        Err(NhtsaError::EmptyResults) => Err(AppError::NotFound(
            "no VIN decode results found".to_string(),
        )),
        Err(err) => {
            tracing::error!(error = %err, vin = %trimmed, "NHTSA VIN decode failed");
            Err(AppError::Internal(err.into()))
        }
    }
}
