use std::collections::HashSet;

use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    state::AppState,
};

use super::{
    cache,
    model::{AssignTasksRequest, CacheMetadata, CreateTaskRequest, MyTasksResponse, Task},
    repository,
};

fn validate_title(title: &str) -> AppResult<&str> {
    let title = title.trim();

    if title.is_empty() || title.chars().count() > 255 {
        return Err(AppError::BadRequest(
            "Task title must contain between 1 and 255 characters",
        ));
    }

    Ok(title)
}

fn validate_assignment(task_ids: &[Uuid]) -> AppResult<()> {
    if task_ids.is_empty() {
        return Err(AppError::BadRequest("At least one task is required"));
    }

    if task_ids.len() > 100 {
        return Err(AppError::BadRequest(
            "A maximum of 100 tasks can be assigned at once",
        ));
    }

    let unique: HashSet<Uuid> = task_ids.iter().copied().collect();

    if unique.len() != task_ids.len() {
        return Err(AppError::BadRequest("Duplicate task IDs are not allowed"));
    }

    Ok(())
}

pub async fn create(state: &AppState, admin_id: Uuid, input: CreateTaskRequest) -> AppResult<Task> {
    let title = validate_title(&input.title)?;

    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if description.is_some_and(|value| value.chars().count() > 5000) {
        return Err(AppError::BadRequest(
            "Description cannot exceed 5000 characters",
        ));
    }

    let task = repository::create(&state.db, title, description, admin_id).await?;

    tracing::info!(
        task_id = %task.id,
        admin_id = %admin_id,
        "Task created"
    );

    Ok(task)
}

pub async fn assign(
    state: &AppState,
    admin_id: Uuid,
    input: AssignTasksRequest,
) -> AppResult<Vec<Task>> {
    validate_assignment(&input.task_ids)?;

    let tasks = repository::assign(&state.db, &input.task_ids, input.assigned_to).await?;

    tracing::info!(
        admin_id = %admin_id,
        staff_id = %input.assigned_to,
        task_count = tasks.len(),
        "Tasks assigned"
    );

    Ok(tasks)
}

pub async fn my_tasks(state: &AppState, user_id: Uuid) -> AppResult<MyTasksResponse> {
    let version = repository::cache_version(&state.db, user_id).await?;

    let cache_key = cache::key(user_id, version);

    let mut redis = state.redis.clone();

    if let Some(tasks) = cache::get(&mut redis, &cache_key).await {
        tracing::debug!(%user_id, "Task cache hit");

        return Ok(MyTasksResponse {
            total: tasks.len(),
            tasks,
            cache: CacheMetadata {
                hit: true,
                source: "redis",
            },
        });
    }

    tracing::debug!(%user_id, "Task cache miss");

    let tasks = repository::list_assigned(&state.db, user_id).await?;

    cache::set(&mut redis, &cache_key, &tasks).await;

    Ok(MyTasksResponse {
        total: tasks.len(),
        tasks,
        cache: CacheMetadata {
            hit: false,
            source: "database",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_title() {
        assert!(validate_title("   ").is_err());
    }

    #[test]
    fn rejects_long_title() {
        assert!(validate_title(&"x".repeat(256)).is_err());
    }

    #[test]
    fn trims_title() {
        assert_eq!(validate_title("  Example task  ").unwrap(), "Example task");
    }

    #[test]
    fn rejects_empty_assignment() {
        assert!(validate_assignment(&[]).is_err());
    }

    #[test]
    fn rejects_duplicate_task_ids() {
        let id = Uuid::new_v4();

        assert!(validate_assignment(&[id, id]).is_err());
    }

    #[test]
    fn accepts_valid_assignment() {
        let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];

        assert!(validate_assignment(&ids).is_ok());
    }
}
