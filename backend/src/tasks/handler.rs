use axum::{Json, extract::State, http::StatusCode};
use serde_json::{Value, json};

use crate::{
    auth::extractor::{AdminUser, AuthenticatedUser},
    error::AppResult,
    state::AppState,
};

use super::{
    model::{AssignTasksRequest, CreateTaskRequest, MyTasksResponse},
    repository, service,
};

pub async fn create_task(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Json(input): Json<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let task = service::create(&state, admin.sub, input).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Task created successfully",
            "task": task
        })),
    ))
}

pub async fn list_tasks(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> AppResult<Json<Value>> {
    let tasks = repository::list_all(&state.db).await?;

    Ok(Json(json!({
        "total": tasks.len(),
        "tasks": tasks
    })))
}

pub async fn list_staff(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> AppResult<Json<Value>> {
    let staff = repository::list_staff(&state.db).await?;

    Ok(Json(json!({
        "total": staff.len(),
        "staff": staff
    })))
}

pub async fn assign_tasks(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Json(input): Json<AssignTasksRequest>,
) -> AppResult<Json<Value>> {
    let tasks = service::assign(&state, admin.sub, input).await?;

    Ok(Json(json!({
        "message": "Tasks assigned successfully",
        "assigned_count": tasks.len(),
        "tasks": tasks
    })))
}

pub async fn view_my_tasks(
    State(state): State<AppState>,
    AuthenticatedUser(user): AuthenticatedUser,
) -> AppResult<Json<MyTasksResponse>> {
    let response = service::my_tasks(&state, user.sub).await?;

    Ok(Json(response))
}

pub async fn update_task(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    axum::extract::Path(id): axum::extract::Path<uuid::Uuid>,
    Json(patch): Json<super::model::UpdateTask>,
) -> AppResult<Json<Value>> {
    let task = service::update(&state, id, patch).await?;
    Ok(Json(json!({"task":task})))
}
