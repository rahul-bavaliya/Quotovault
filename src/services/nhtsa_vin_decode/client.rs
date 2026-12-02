use crate::core::http_client::{HttpClient, HttpClientError};
use crate::services::nhtsa_vin_decode::models::{DecodedVinRecord, NhtsaDecodeResponse, VinDecodeResult};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NhtsaError {
    #[error("HTTP client error: {0}")]
    Http(#[from] HttpClientError),

    #[error("NHTSA API returned no VIN decode results")]
    EmptyResults,
}

pub async fn decode_vin(
    client: &HttpClient,
    base_url: &str,
    endpoint_path: &str,
    vin: &str,
    model_year: Option<u16>,
) -> Result<VinDecodeResult, NhtsaError> {
    let clean_base = base_url.trim_end_matches('/');
    let clean_endpoint = endpoint_path.trim_start_matches('/');
    let clean_vin = vin.trim();

    let url = format!("{clean_base}/{clean_endpoint}/{clean_vin}");
    tracing::info!(vin = %clean_vin, url = %url, "calling NHTSA VIN decode API");

    let mut query_params: Vec<(&str, String)> = vec![("format", "json".to_string())];
    if let Some(year) = model_year {
        query_params.push(("modelyear", year.to_string()));
    }

    let parsed: NhtsaDecodeResponse = client
        .get_json(&url, Some(&query_params), None)
        .await?;

    if parsed.results.is_empty() {
        return Err(NhtsaError::EmptyResults);
    }

    let vehicle = Some(DecodedVinRecord::from_items(clean_vin, &parsed.results));

    Ok(VinDecodeResult {
        vin: clean_vin.to_string(),
        search_criteria: parsed.search_criteria,
        provider_message: parsed.message,
        count: parsed.count,
        vehicle,
    })
}