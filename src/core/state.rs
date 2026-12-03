// Core modules for the application
// /src/core/state.rs

use crate::core::{config::AppConfig, http_client::HttpClient};
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub http_client: HttpClient,
    pub db: PgPool,
}

impl AppState {
    pub fn new(config: AppConfig, http_client: HttpClient, db: PgPool) -> Self {
        Self {
            config: Arc::new(config),
            http_client,
            db,
        }
    }
}