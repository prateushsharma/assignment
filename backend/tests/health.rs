use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_json() {
    let request = Request::get("/health").body(Body::empty()).unwrap();

    let response = backend::health_router().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");

    let bytes = to_bytes(response.into_body(), 1024).await.unwrap();

    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(body, serde_json::json!({"status": "ok"}));
}
