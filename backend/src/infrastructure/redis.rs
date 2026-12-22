use std::{error::Error, time::Duration};

use redis::{Client, aio::ConnectionManager};
use tokio::time::timeout;

pub async fn connect(redis_url: &str) -> Result<ConnectionManager, Box<dyn Error>> {
    let client = Client::open(redis_url)?;

    let mut connection = timeout(Duration::from_secs(10), ConnectionManager::new(client)).await??;

    let response: String = timeout(
        Duration::from_secs(3),
        redis::cmd("PING").query_async(&mut connection),
    )
    .await??;

    if response != "PONG" {
        return Err("Unexpected Redis PING response".into());
    }

    tracing::info!("Redis connection initialized");

    Ok(connection)
}
