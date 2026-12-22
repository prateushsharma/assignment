use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

use super::model::{StaffMember, Task};

pub async fn create(
    db: &PgPool,
    title: &str,
    description: Option<&str>,
    created_by: Uuid,
    status: &str,
    priority: &str,
) -> AppResult<Task> {
    let task = sqlx::query_as::<_, Task>(
        r#"
        INSERT INTO tasks (
            title,
            description,
            created_by_id,status,priority
        )
        VALUES ($1, $2, $3,$4,$5)
        RETURNING
            id,
            title,
            description,
            status,priority,created_by_id AS created_by,
            assigned_to_id AS assigned_to,
            created_at,
            updated_at
        "#,
    )
    .bind(title)
    .bind(description)
    .bind(created_by)
    .bind(status)
    .bind(priority)
    .fetch_one(db)
    .await?;

    Ok(task)
}

pub async fn list_all(db: &PgPool) -> AppResult<Vec<Task>> {
    let tasks = sqlx::query_as::<_, Task>(
        r#"
        SELECT
            id,
            title,
            description,
            status,priority,created_by_id AS created_by,
            assigned_to_id AS assigned_to,
            created_at,
            updated_at
        FROM tasks
        ORDER BY created_at DESC, id DESC
        "#,
    )
    .fetch_all(db)
    .await?;

    Ok(tasks)
}

pub async fn list_assigned(db: &PgPool, user_id: Uuid) -> AppResult<Vec<Task>> {
    let tasks = sqlx::query_as::<_, Task>(
        r#"
        SELECT
            id,
            title,
            description,
            status,priority,created_by_id AS created_by,
            assigned_to_id AS assigned_to,
            created_at,
            updated_at
        FROM tasks
        WHERE assigned_to_id = $1
        ORDER BY CASE priority WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END, created_at DESC, id DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;

    Ok(tasks)
}

pub async fn list_staff(db: &PgPool) -> AppResult<Vec<StaffMember>> {
    let staff = sqlx::query_as::<_, StaffMember>(
        r#"
        SELECT id, full_name AS name, email
        FROM users
        WHERE role = 'STAFF'
        ORDER BY name, id
        "#,
    )
    .fetch_all(db)
    .await?;

    Ok(staff)
}

pub async fn viewer(db: &PgPool, user_id: Uuid) -> AppResult<(i64, String, String)> {
    sqlx::query_as(
        r#"
        SELECT task_cache_version,email,lower(role)
        FROM users
        WHERE id = $1
        "#,
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or(AppError::Unauthorized("User no longer exists"))
}

pub async fn assign(db: &PgPool, task_ids: &[Uuid], assigned_to: Uuid) -> AppResult<Vec<Task>> {
    let mut transaction = db.begin().await?;

    let staff_exists = sqlx::query_scalar::<_, Uuid>(
        r#"
        SELECT id
        FROM users
        WHERE id = $1 AND role = 'STAFF'
        FOR KEY SHARE
        "#,
    )
    .bind(assigned_to)
    .fetch_optional(&mut *transaction)
    .await?;

    if staff_exists.is_none() {
        return Err(AppError::NotFound("Staff member not found"));
    }

    let previous_assignees = sqlx::query_scalar::<_, Option<Uuid>>(
        r#"
            SELECT assigned_to_id
            FROM tasks
            WHERE id = ANY($1)
            ORDER BY id
            FOR UPDATE
            "#,
    )
    .bind(task_ids)
    .fetch_all(&mut *transaction)
    .await?;

    if previous_assignees.len() != task_ids.len() {
        return Err(AppError::NotFound("One or more tasks do not exist"));
    }

    let mut affected_users: Vec<Uuid> = previous_assignees.into_iter().flatten().collect();

    affected_users.push(assigned_to);
    affected_users.sort_unstable();
    affected_users.dedup();

    let updated = sqlx::query_as::<_, Task>(
        r#"
        UPDATE tasks
        SET assigned_to_id = $1,
            updated_at = CURRENT_TIMESTAMP
        WHERE id = ANY($2)
        RETURNING
            id,
            title,
            description,
            status,priority,created_by_id AS created_by,
            assigned_to_id AS assigned_to,
            created_at,
            updated_at
        "#,
    )
    .bind(assigned_to)
    .bind(task_ids)
    .fetch_all(&mut *transaction)
    .await?;

    for user_id in affected_users {
        sqlx::query(
            r#"
            UPDATE users
            SET task_cache_version = task_cache_version + 1
            WHERE id = $1
            "#,
        )
        .bind(user_id)
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;

    Ok(updated)
}

pub async fn update(db: &PgPool, id: Uuid, patch: super::model::UpdateTask) -> AppResult<Task> {
    let mut tx = db.begin().await?;
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET status=coalesce($2,status),priority=coalesce($3,priority),
 title=coalesce($4,title),description=coalesce($5,description),updated_at=now()
 WHERE id=$1 RETURNING id,title,description,status,priority,created_by_id AS created_by,
 assigned_to_id AS assigned_to,created_at,updated_at",
    )
    .bind(id)
    .bind(patch.status)
    .bind(patch.priority)
    .bind(patch.title)
    .bind(patch.description)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::NotFound("Task not found"))?;
    if let Some(uid) = task.assigned_to {
        sqlx::query("UPDATE users SET task_cache_version=task_cache_version+1 WHERE id=$1")
            .bind(uid)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(task)
}
