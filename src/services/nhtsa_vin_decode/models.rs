// NHTSA VIN Decode Service Model
// /src/services/nhtsa_vin_decode/models.rs

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub struct NhtsaVariableItem {
    pub value: Option<String>,
    pub value_id: Option<String>,
    pub variable: String,
    pub variable_id: u32,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "PascalCase")]
pub struct NhtsaDecodeResponse {
    pub count: usize,
    pub message: String,
    pub search_criteria: Option<String>,
    pub results: Vec<NhtsaVariableItem>,
}

#[derive(Clone, Debug, Default, Serialize, ToSchema)]
pub struct DecodedVinRecord {
    pub vin: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub model_year: Option<String>,
    pub trim: Option<String>,
    pub engine_model: Option<String>,
    pub engine_power: Option<String>,
    pub engine_configuration: Option<String>,
    pub fuel_type_primary: Option<String>,
    pub fuel_type_secondary: Option<String>,
    pub top_speed_mph: Option<String>,
    pub vehicle_type: Option<String>,
    pub vehicle_descriptor: Option<String>,
    pub manufacturer_name: Option<String>,
    pub plant_city: Option<String>,
    pub plant_state: Option<String>,
    pub plant_country: Option<String>,
    pub plant_company_name: Option<String>,
    pub destination_market: Option<String>,
    pub error_code: Option<String>,
    pub error_text: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct VinDecodeResult {
    pub vin: String,
    pub search_criteria: Option<String>,
    pub provider_message: String,
    pub count: usize,
    pub vehicle: Option<DecodedVinRecord>,
}

impl DecodedVinRecord {
    pub fn from_items(vin: &str, items: &[NhtsaVariableItem]) -> Self {
        let map: HashMap<&str, String> = items
            .iter()
            .filter_map(|item| {
                item.value
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(|v| (item.variable.as_str(), v.to_string()))
            })
            .collect();

        Self {
            vin: Some(vin.to_string()),
            make: map.get("Make").cloned(),
            model: map.get("Model").cloned(),
            model_year: map.get("Model Year").cloned(),
            vehicle_descriptor: map.get("Vehicle Descriptor").cloned(),
            manufacturer_name: map.get("Manufacturer Name").cloned(),
            destination_market: map.get("Destination Market").cloned(),
            error_code: map.get("Error Code").cloned(),
            error_text: map.get("Error Text").cloned(),
            trim: map.get("Trim").cloned(),
            engine_model: map.get("Engine Model").cloned(),
            engine_power: map.get("Engine Power (kW)").cloned(),
            engine_configuration: map.get("Engine Configuration").cloned(),
            fuel_type_primary: map.get("Fuel Type - Primary").cloned(),
            fuel_type_secondary: map.get("Fuel Type - Secondary").cloned(),
            top_speed_mph: map.get("Top Speed (mph)").cloned(),
            vehicle_type: map.get("Vehicle Type").cloned(),
            plant_city: map.get("Plant City").cloned(),
            plant_state: map.get("Plant State").cloned(),
            plant_country: map.get("Plant Country").cloned(),
            plant_company_name: map.get("Plant Company Name").cloned(),
        }
    }
}
