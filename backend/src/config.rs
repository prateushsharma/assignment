use std::{env, error::Error, net::SocketAddr};
use tracing_subscriber::EnvFilter;

pub struct Config {
    pub addr: SocketAddr,
    pub log_filter: EnvFilter,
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

        Ok(Self {
            addr: setting("APP_ADDR", "127.0.0.1:8080")?
                .parse()
                .map_err(|e| format!("Invalid APP_ADDR: {e}"))?,
            log_filter: EnvFilter::try_new(setting("RUST_LOG", "info,tower_http=debug")?)?,
        })
    }
}
