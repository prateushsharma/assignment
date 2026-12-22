type Mailbox = tokio::sync::Mutex<Option<(std::time::Instant, serde_json::Value)>>;
use std::{env, error::Error, sync::Arc};

use redis::aio::ConnectionManager;
use sqlx::PgPool;

use crate::auth::password;

pub struct AuthConfig {
    pub jwt_secret: String,
    pub otp_secret: String,
    pub development: bool,
    pub admin_password: String,
    pub staff_password: String,
    pub dummy_hash: String,
}

impl AuthConfig {
    pub async fn load() -> Result<Self, Box<dyn Error>> {
        let jwt_secret = env::var("JWT_SECRET")?;
        let otp_secret = env::var("OTP_SECRET")?;

        if jwt_secret.len() < 32
            || otp_secret.len() < 32
            || jwt_secret == otp_secret
            || jwt_secret.starts_with("replace_")
            || otp_secret.starts_with("replace_")
        {
            return Err("Configure separate random JWT and OTP secrets".into());
        }

        let development = env::var("APP_ENV").is_ok_and(|value| value == "development");

        let (admin_password, staff_password) = if development {
            (env::var("ADMIN_PASSWORD")?, env::var("STAFF_PASSWORD")?)
        } else {
            (String::new(), String::new())
        };

        let dummy_hash = password::hash(uuid::Uuid::new_v4().to_string()).await?;

        Ok(Self {
            jwt_secret,
            otp_secret,
            development,
            admin_password,
            staff_password,
            dummy_hash,
        })
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: ConnectionManager,
    pub auth: Arc<AuthConfig>,
    pub mailbox: Arc<Mailbox>,
}

impl AppState {
    pub fn new(db: PgPool, redis: ConnectionManager, auth: AuthConfig) -> Self {
        Self {
            db,
            redis,
            auth: Arc::new(auth),
            mailbox: Arc::default(),
        }
    }
}
