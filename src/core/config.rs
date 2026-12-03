// Core modules for the application
// /src/core/config.rs

use std::env;
use std::fmt;
use std::net::SocketAddr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Production,
    Other(String),
}

impl AppEnv {
    pub fn from_str_value(val: &str) -> Self {
        match val.trim().to_lowercase().as_str() {
            "dev" | "development" => Self::Development,
            "prod" | "production" => Self::Production,
            other => Self::Other(other.to_string()),
        }
    }
}

impl fmt::Display for AppEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Development => write!(f, "development"),
            Self::Production => write!(f, "production"),
            Self::Other(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Clone)]
pub struct AppConfig {
    pub app_name: String,
    pub app_version: String,
    pub app_description: String,
    pub app_env: AppEnv,
    pub server_host: String,
    pub server_port: u16,
    pub api_version: String,
    pub api_base_path: String,
    pub rust_log_style: String,
    pub rust_log: String,
    pub postgres_user: String,
    pub postgres_password: String,
    pub postgres_db: String,
    pub postgres_host: String,
    pub postgres_port: u16,
    pub database_url: String,
    pub database_ssl_mode: String,
    pub auth_secret: String,
    pub nhtsa_api_base_url: String,
    pub nhtsa_vin_decode_endpoint: String,
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("app_name", &self.app_name)
            .field("app_version", &self.app_version)
            .field("app_description", &self.app_description)
            .field("app_env", &self.app_env)
            .field("server_host", &self.server_host)
            .field("server_port", &self.server_port)
            .field("api_version", &self.api_version)
            .field("api_base_path", &self.api_base_path)
            .field("rust_log_style", &self.rust_log_style)
            .field("rust_log", &self.rust_log)
            .field("postgres_user", &self.postgres_user)
            .field("postgres_password", &"[REDACTED]")
            .field("postgres_db", &self.postgres_db)
            .field("postgres_host", &self.postgres_host)
            .field("postgres_port", &self.postgres_port)
            .field("database_url", &redact_database_url(&self.database_url))
            .field("database_ssl_mode", &self.database_ssl_mode)
            .field("auth_secret", &"[REDACTED]")
            .field("nhtsa_api_base_url", &self.nhtsa_api_base_url)
            .field("nhtsa_vin_decode_endpoint", &self.nhtsa_vin_decode_endpoint)
            .finish()
    }
}

impl AppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        if let Err(err) = dotenv::dotenv()
            && !err.not_found()
        {
            return Err(ConfigError::DotEnv(err.to_string()));
        }

        let app_name = required("APP_NAME")?;
        let app_version = required("APP_VERSION")?;
        let app_description = required("APP_DESCRIPTION")?;
        let app_env = AppEnv::from_str_value(&required("APP_ENV")?);

        let server_host = required("SERVER_HOST")?;
        let server_port = parse_port("SERVER_PORT")?;

        let api_version = required("API_VERSION")?;
        let api_base_path = match env::var("API_BASE_PATH") {
            Ok(val) => {
                let trimmed = val.trim();
                if trimmed.is_empty() || trimmed.contains("$(API_VERSION)") {
                    format!("/api/{api_version}")
                } else {
                    trimmed.to_string()
                }
            }
            Err(_) => format!("/api/{api_version}"),
        };

        let rust_log_style = required("RUST_LOG_STYLE")?;
        let rust_log = required("RUST_LOG")?;

        let postgres_user = required("POSTGRES_USER")?;
        let postgres_password = required("POSTGRES_PASSWORD")?;
        let postgres_db = required("POSTGRES_DB")?;
        let postgres_host = required("POSTGRES_HOST")?;
        let postgres_port = parse_port("POSTGRES_PORT")?;
        let database_url = required("DATABASE_URL")?;

        let default_ssl_mode = match app_env {
            AppEnv::Production => "require",
            AppEnv::Development | AppEnv::Other(_) => "prefer",
        };
        let database_ssl_mode = optional_or("DATABASE_SSL_MODE", default_ssl_mode);

        let auth_secret = required("AUTH_SECRET")?;
        let nhtsa_api_base_url =
            optional_or("NHTSA_API_BASE_URL", "https://vpic.nhtsa.dot.gov/api");
        let nhtsa_vin_decode_endpoint =
            optional_or("NHTSA_VIN_DECODE_ENDPOINT", "/vehicles/DecodeVinValues");

        Ok(Self {
            app_name,
            app_version,
            app_description,
            app_env,
            server_host,
            server_port,
            api_version,
            api_base_path,
            rust_log_style,
            rust_log,
            postgres_user,
            postgres_password,
            postgres_db,
            postgres_host,
            postgres_port,
            database_url,
            database_ssl_mode,
            auth_secret,
            nhtsa_api_base_url,
            nhtsa_vin_decode_endpoint,
        })
    }

    pub fn socket_addr(&self) -> Result<SocketAddr, ConfigError> {
        let target = format!("{}:{}", self.server_host, self.server_port);
        target
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::InvalidSocketAddr(target))
    }
}

fn redact_database_url(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return "[REDACTED]".to_string();
    };
    let after_scheme = &url[scheme_end + 3..];
    let Some(at_pos) = after_scheme.find('@') else {
        return url.to_string();
    };
    format!(
        "{}://***:***@{}",
        &url[..scheme_end],
        &after_scheme[at_pos + 1..]
    )
}

#[derive(Debug)]
pub enum ConfigError {
    DotEnv(String),
    MissingVar(&'static str),
    InvalidPort { key: &'static str, value: String },
    InvalidSocketAddr(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DotEnv(msg) => write!(f, "failed to load .env file: {msg}"),
            Self::MissingVar(key) => write!(f, "missing required environment variable: {key}"),
            Self::InvalidPort { key, value } => {
                write!(f, "invalid port number for {key}: '{value}'")
            }
            Self::InvalidSocketAddr(addr) => write!(f, "invalid server socket address: '{addr}'"),
        }
    }
}

impl std::error::Error for ConfigError {}

fn required(key: &'static str) -> Result<String, ConfigError> {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or(ConfigError::MissingVar(key))
}

fn parse_port(key: &'static str) -> Result<u16, ConfigError> {
    let val = required(key)?;
    val.parse::<u16>()
        .map_err(|_| ConfigError::InvalidPort { key, value: val })
}

fn optional_or(key: &'static str, default: &str) -> String {
    env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}