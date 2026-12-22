use axum::{Json, extract::State};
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
            "jamesbond@example.com",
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
                full_name, email, role, hashed_password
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
                "email": "jamesbond@example.com",
                "role": "STAFF"
            }
        ]
    })))
}

pub async fn latest_email(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let mut log = state.mailbox.lock().await;
    if let Some((expiry, message)) = log.as_ref()
        && *expiry > std::time::Instant::now()
    {
        return Ok(Json(message.clone()));
    }
    *log = None;
    Err(AppError::NotFound("No recent verification email"))
}
