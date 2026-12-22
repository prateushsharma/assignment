use std::time::Duration;

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use tokio::time::timeout;

use crate::state::AppState;

#[derive(Serialize)]
pub struct ReadinessResponse {
    status: &'static str,
    postgres: bool,
    redis: bool,
}

pub async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<ReadinessResponse>) {
    let mut redis_connection = state.redis.clone();

    let postgres_check = async {
        matches!(
            timeout(
                Duration::from_secs(2),
                sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(&state.db)
            )
            .await,
            Ok(Ok(1))
        )
    };

    let redis_check = async {
        matches!(
            timeout(
                Duration::from_secs(2),
                redis::cmd("PING")
                    .query_async::<String>(&mut redis_connection)
            )
            .await,
            Ok(Ok(response)) if response == "PONG"
        )
    };

    let (postgres, redis) = tokio::join!(postgres_check, redis_check);

    let ready = postgres && redis;

    let status_code = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (
        status_code,
        Json(ReadinessResponse {
            status: if ready { "ready" } else { "unavailable" },
            postgres,
            redis,
        }),
    )
}
