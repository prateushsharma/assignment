mod config;

use std::error::Error;

use backend::{
    infrastructure::{database, redis},
    state::AppState,
};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = config::Config::load()?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .init();

    let db = database::connect(&config.database_url, config.database_max_connections).await?;

    let redis = redis::connect(&config.redis_url).await?;

    let auth = backend::state::AuthConfig::load().await?;
    let state = AppState::new(db.clone(), redis, auth);

    let listener = TcpListener::bind(config.addr).await?;

    tracing::info!(
        address = %listener.local_addr()?,
        "API listening"
    );

    axum::serve(listener, backend::router(state))
        .with_graceful_shutdown(shutdown())
        .await?;

    db.close().await;

    tracing::info!("PostgreSQL connection pool closed");

    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut terminate = signal(SignalKind::terminate()).expect("install SIGTERM handler");

        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                result.expect("install Ctrl+C handler")
            },
            _ = terminate.recv() => {}
        }
    }

    #[cfg(not(unix))]
    tokio::signal::ctrl_c()
        .await
        .expect("install Ctrl+C handler");

    tracing::info!("Shutting down");
}
