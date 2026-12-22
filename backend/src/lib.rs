pub mod infrastructure;
pub mod state;

use axum::{Json, Router, routing::get};
use serde::Serialize;
use tower_http::trace::TraceLayer;

use infrastructure::readiness::readiness;
use state::AppState;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

pub fn health_router() -> Router {
    Router::new().route("/health", get(health))
}

pub fn router(state: AppState) -> Router {
    let application_routes = Router::new()
        .route("/ready", get(readiness))
        .with_state(state);

    health_router()
        .merge(application_routes)
        .layer(TraceLayer::new_for_http())
}
