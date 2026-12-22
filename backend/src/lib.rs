pub mod auth;
pub mod dev;
pub mod error;
pub mod infrastructure;
pub mod state;
pub mod tasks;
pub mod users;

use axum::{
    Json, Router,
    http::{
        HeaderValue, Method,
        header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS},
    },
    response::Html,
    routing::{get, post},
};
use serde::Serialize;
use serde_json::Value;
use tower_http::{cors::CorsLayer, set_header::SetResponseHeaderLayer, trace::TraceLayer};

use infrastructure::readiness::readiness;
use state::AppState;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn openapi() -> Json<Value> {
    Json(
        serde_json::from_str(include_str!("../openapi.json"))
            .expect("OpenAPI specification must be valid JSON"),
    )
}

async fn swagger_ui() -> Html<&'static str> {
    Html(include_str!("../swagger.html"))
}

pub fn health_router() -> Router {
    Router::new().route("/health", get(health))
}

pub fn router(state: AppState) -> Router {
    let development = state.auth.development;

    let mut routes = Router::new()
        .route("/ready", get(readiness))
        .route("/auth/login", post(auth::handler::login))
        .route("/auth/verify-2fa", post(auth::handler::verify_2fa))
        .route("/auth/me", get(auth::handler::me))
        .route(
            "/tasks",
            get(tasks::handler::list_tasks).post(tasks::handler::create_task),
        )
        .route(
            "/tasks/{id}",
            axum::routing::patch(tasks::handler::update_task),
        )
        .route("/tasks/assign", post(tasks::handler::assign_tasks))
        .route("/tasks/view-my-tasks", get(tasks::handler::view_my_tasks))
        .route("/users/staff", get(tasks::handler::list_staff));

    if development {
        routes = routes
            .route("/seed/users", post(dev::seed_users))
            .route("/dev/email-logs/latest", get(dev::latest_email))
            .route("/openapi.json", get(openapi))
            .route("/swagger-ui", get(swagger_ui))
            .route("/swagger-ui/", get(swagger_ui));

        tracing::warn!("Development endpoints enabled");
    }

    let mut app = health_router()
        .merge(routes.with_state(state))
        .layer(SetResponseHeaderLayer::overriding(
            X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(TraceLayer::new_for_http());

    if development {
        let origins = [
            HeaderValue::from_static("http://localhost:5173"),
            HeaderValue::from_static("http://127.0.0.1:5173"),
        ];

        let cors = CorsLayer::new()
            .allow_origin(origins)
            .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::OPTIONS])
            .allow_headers([AUTHORIZATION, CONTENT_TYPE]);

        app = app.layer(cors);
    }

    app
}
