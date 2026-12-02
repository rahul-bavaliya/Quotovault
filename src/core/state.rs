// Core modules for the application
// /src/core/state.rs

use crate::core::{config::AppConfig, http_client::HttpClient};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub http_client: HttpClient,
}

impl AppState {
    pub fn new(config: AppConfig, http_client: HttpClient) -> Self {
        Self {
            config: Arc::new(config),
            http_client,
        }
    }
}
