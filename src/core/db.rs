// Universal async PostgreSQL client backed by `diesel-async` with `rustls` TLS.
// /src/core/db.rs

use crate::core::config::AppConfig;
use diesel::ConnectionError;
use diesel_async::{
    AsyncPgConnection, RunQueryDsl,
    pooled_connection::{
        AsyncDieselConnectionManager, ManagerConfig,
        deadpool::{Object, Pool, PoolError},
    },
};
use rustls::{ClientConfig, RootCertStore};
use std::fmt;
use std::time::Duration;
use thiserror::Error;
use tokio_postgres_rustls::MakeRustlsConnect;

pub type DbPool = Pool<AsyncPgConnection>;
pub type DbConn = Object<AsyncPgConnection>;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("failed to build database connection pool: {0}")]
    PoolBuild(String),

    #[error("timed out waiting for a database connection")]
    AcquireTimeout,

    #[error("database pool error: {0}")]
    Pool(#[from] PoolError),

    #[error("database query error: {0}")]
    Query(#[from] diesel::result::Error),
}

#[derive(Clone)]
pub struct DbClient {
    pool: DbPool,
    acquire_timeout: Duration,
}

impl fmt::Debug for DbClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = self.pool.status();
        f.debug_struct("DbClient")
            .field("pool_size", &status.size)
            .field("pool_available", &status.available)
            .field("pool_max_size", &status.max_size)
            .field("acquire_timeout", &self.acquire_timeout)
            .finish()
    }
}

impl DbClient {
    /// Builds a `diesel-async` PostgreSQL connection pool with `rustls` TLS
    /// and verifies connectivity with a startup `SELECT 1` ping.
    pub async fn connect(config: &AppConfig) -> Result<Self, DbError> {
        let client = Self::new(
            &config.database_url,
            &config.database_ssl_mode,
            10,
            Duration::from_secs(5),
        )?;

        client.ping().await?;
        tracing::info!(
            ssl_mode = %config.database_ssl_mode,
            "connected to PostgreSQL successfully"
        );

        Ok(client)
    }

    pub fn new(
        database_url: &str,
        ssl_mode: &str,
        max_connections: usize,
        acquire_timeout: Duration,
    ) -> Result<Self, DbError> {
        let tls = build_tls_connector();
        let effective_url = ensure_ssl_mode(database_url, ssl_mode);

        let mut manager_config = ManagerConfig::default();
        manager_config.custom_setup = Box::new(move |url| {
            let tls = tls.clone();
            Box::pin(async move {
                let (client, conn) = tokio_postgres::connect(url, tls)
                    .await
                    .map_err(|e| ConnectionError::BadConnection(e.to_string()))?;

                AsyncPgConnection::try_from_client_and_connection(client, conn).await
            })
        });

        let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new_with_config(
            effective_url,
            manager_config,
        );

        let pool = Pool::builder(manager)
            .max_size(max_connections)
            .build()
            .map_err(|e| DbError::PoolBuild(e.to_string()))?;

        Ok(Self {
            pool,
            acquire_timeout,
        })
    }

    /// Acquires a pooled async PostgreSQL connection within `acquire_timeout`.
    pub async fn conn(&self) -> Result<DbConn, DbError> {
        tokio::time::timeout(self.acquire_timeout, self.pool.get())
            .await
            .map_err(|_| DbError::AcquireTimeout)?
            .map_err(DbError::from)
    }

    /// Verifies database reachability with `SELECT 1`.
    pub async fn ping(&self) -> Result<(), DbError> {
        let mut conn = self.conn().await?;
        diesel::sql_query("SELECT 1").execute(&mut conn).await?;
        Ok(())
    }

    /// Returns the underlying `deadpool` pool for direct use when needed.
    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    /// Returns current connection pool metrics.
    pub fn status(&self) -> DbPoolStatus {
    let s = self.pool.status();
    DbPoolStatus {
        size: s.size,
        available: s.available,
        max_size: s.max_size,
        }
    }
}

fn build_tls_connector() -> MakeRustlsConnect {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    let mut root_store = RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    let tls_config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();

    MakeRustlsConnect::new(tls_config)
}

fn ensure_ssl_mode(database_url: &str, ssl_mode: &str) -> String {
    if database_url.contains("sslmode=") {
        return database_url.to_string();
    }
    let separator = if database_url.contains('?') { '&' } else { '?' };
    format!("{database_url}{separator}sslmode={ssl_mode}")
}


#[derive(Debug, Clone, Copy)]
pub struct DbPoolStatus {
    pub size: usize,
    pub available: usize,
    pub max_size: usize,
}