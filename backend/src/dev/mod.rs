use axum::{Json, extract::State};
use redis::AsyncCommands;
use serde_json::{Value, json};

use crate::{
    auth::password,
    error::{AppError, AppResult},
    state::AppState,
    users::model::Role,
};

pub async fn seed_users(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let accounts = [
        (
            "Admin",
            "admin@example.com",
            Role::Admin,
            state.auth.admin_password.clone(),
        ),
        (
            "James Bond",
            "james@example.com",
            Role::Staff,
            state.auth.staff_password.clone(),
        ),
    ];

    let mut prepared = Vec::new();

    for (name, email, role, plain_password) in accounts {
        let hash = password::hash(plain_password).await?;

        prepared.push((name, email, role, hash));
    }

    let mut transaction = state.db.begin().await?;
    let mut created = 0;

    for (name, email, role, hash) in prepared {
        let result = sqlx::query(
            r#"
            INSERT INTO users (
                name, email, role, password_hash
            )
            VALUES ($1, $2, $3, $4)
            ON CONFLICT (lower(email)) DO NOTHING
            "#,
        )
        .bind(name)
        .bind(email)
        .bind(role.as_str())
        .bind(hash)
        .execute(&mut *transaction)
        .await?;

        created += result.rows_affected();
    }

    transaction.commit().await?;

    Ok(Json(json!({
        "message": "Development users initialized",
        "created": created,
        "accounts": [
            {
                "name": "Admin",
                "email": "admin@example.com",
                "role": "ADMIN"
            },
            {
                "name": "James Bond",
                "email": "james@example.com",
                "role": "STAFF"
            }
        ]
    })))
}

pub async fn latest_email(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let mut connection = state.redis.clone();

    let message: Option<String> = connection.get("dev:email:latest").await?;

    let message = message.ok_or(AppError::NotFound("No recent verification email"))?;

    let value = serde_json::from_str(&message).map_err(|_| AppError::Internal)?;

    Ok(Json(value))
}
