mod config;

use std::error::Error;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = config::Config::load()?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .init();

    let listener = TcpListener::bind(config.addr).await?;

    tracing::info!(
        address = %listener.local_addr()?,
        "API listening"
    );

    axum::serve(listener, backend::router())
        .with_graceful_shutdown(shutdown())
        .await?;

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
