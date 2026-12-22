pub mod auth;
pub mod dev;
pub mod error;
pub mod infrastructure;
pub mod state;
pub mod tasks;
pub mod users;

use axum::{
    Json, Router,
    routing::{get, post},
};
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
    let mut routes = Router::new()
        .route("/ready", get(readiness))
        .route("/auth/login", post(auth::handler::login))
        .route("/auth/verify-2fa", post(auth::handler::verify_2fa))
        .route("/auth/me", get(auth::handler::me))
        .route(
            "/tasks",
            get(tasks::handler::list_tasks).post(tasks::handler::create_task),
        )
        .route("/tasks/assign", post(tasks::handler::assign_tasks))
        .route("/tasks/view-my-tasks", get(tasks::handler::view_my_tasks))
        .route("/users/staff", get(tasks::handler::list_staff));

    if state.auth.development {
        routes = routes
            .route("/seed/users", post(dev::seed_users))
            .route("/dev/email-logs/latest", get(dev::latest_email));

        tracing::warn!("Development endpoints enabled");
    }

    health_router()
        .merge(routes.with_state(state))
        .layer(TraceLayer::new_for_http())
}
