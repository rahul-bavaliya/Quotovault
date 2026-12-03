// Core modules for the application
// /src/core/state.rs

use crate::core::{config::AppConfig, db::DbClient, http_client::HttpClient};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub http_client: HttpClient,
    pub db: DbClient,
}

impl AppState {
    pub fn new(config: AppConfig, http_client: HttpClient, db: DbClient) -> Self {
        Self {
            config: Arc::new(config),
            http_client,
            db,
        }
    }
}