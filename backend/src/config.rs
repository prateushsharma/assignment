use std::{env, error::Error, net::SocketAddr};

use tracing_subscriber::EnvFilter;

pub struct Config {
    pub addr: SocketAddr,
    pub log_filter: EnvFilter,
    pub database_url: String,
    pub database_max_connections: u32,
    pub redis_url: String,
}

fn setting(key: &str, default: &str) -> Result<String, env::VarError> {
    match env::var(key) {
        Err(env::VarError::NotPresent) => Ok(default.to_owned()),
        value => value,
    }
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn Error>> {
        if std::path::Path::new(".env").try_exists()? {
            dotenvy::from_path(".env")?;
        }

        let database_max_connections = setting("DATABASE_MAX_CONNECTIONS", "10")?
            .parse::<u32>()
            .map_err(|e| format!("Invalid DATABASE_MAX_CONNECTIONS: {e}"))?;

        if database_max_connections == 0 {
            return Err("DATABASE_MAX_CONNECTIONS must be greater than zero".into());
        }

        Ok(Self {
            addr: setting("APP_ADDR", "127.0.0.1:8080")?
                .parse()
                .map_err(|e| format!("Invalid APP_ADDR: {e}"))?,

            log_filter: EnvFilter::try_new(setting("RUST_LOG", "info,tower_http=debug")?)?,

            database_url: env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is required")?,

            database_max_connections,

            redis_url: env::var("REDIS_URL").map_err(|_| "REDIS_URL is required")?,
        })
    }
}
