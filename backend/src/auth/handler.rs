use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::{extractor::AuthenticatedUser, jwt, otp, password},
    error::{AppError, AppResult},
    state::AppState,
    users::repository,
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct VerifyRequest {
    pub login_challenge_id: Uuid,
    pub code: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> AppResult<Json<Value>> {
    let email = input.email.trim().to_lowercase();

    if email.is_empty()
        || email.len() > 255
        || !email.contains('@')
        || input.password.is_empty()
        || input.password.len() > 1024
    {
        return Err(AppError::BadRequest("Invalid email or password format"));
    }

    let mut redis = state.redis.clone();

    otp::rate_limit(&mut redis, &email, &state.auth.otp_secret).await?;

    let user = repository::find_by_email(&state.db, &email).await?;

    let hash = user
        .as_ref()
        .map(|user| user.password_hash.clone())
        .unwrap_or_else(|| state.auth.dummy_hash.clone());

    let valid = password::verify(input.password, hash).await?;

    let user = user
        .filter(|_| valid)
        .ok_or(AppError::Unauthorized("Invalid email or password"))?;

    if !state.auth.development {
        return Err(AppError::Internal);
    }

    let code = otp::generate();

    let challenge_id = otp::create(&mut redis, user.id, &state.auth.otp_secret, &code).await?;

    // Only the keyed digest goes to Redis. The development mailbox is process-local.
    let expiry = std::time::Instant::now() + std::time::Duration::from_secs(otp::OTP_TTL);
    *state.mailbox.lock().await = Some((
        expiry,
        json!({
            "recipient": user.email, "subject":"Login verification code",
            "code":code, "login_challenge_id":challenge_id, "sent_at":chrono::Utc::now()
        }),
    ));
    let mailbox = state.mailbox.clone();
    tokio::spawn(async move {
        tokio::time::sleep_until(expiry.into()).await;
        let mut log = mailbox.lock().await;
        if log.as_ref().is_some_and(|(until, _)| *until <= expiry) {
            *log = None;
        }
    });

    tracing::info!(
        user_id = %user.id,
        "Verification email delivered to development mailbox"
    );

    Ok(Json(json!({
        "login_challenge_id": challenge_id,
        "message": "Verification code sent",
        "expires_in": otp::OTP_TTL
    })))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(input): Json<VerifyRequest>,
) -> AppResult<Json<Value>> {
    if input.code.len() != 6 || !input.code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::BadRequest(
            "Verification code must contain six digits",
        ));
    }

    let mut redis = state.redis.clone();

    let user_id = otp::verify(
        &mut redis,
        input.login_challenge_id,
        &input.code,
        &state.auth.otp_secret,
    )
    .await?;

    let user = repository::find_by_id(&state.db, user_id)
        .await?
        .ok_or(AppError::Unauthorized("User no longer exists"))?
        .public()?;

    let token = jwt::issue(&user, &state.auth.jwt_secret)?;

    Ok(Json(json!({
        "access_token": token,
        "token_type": "Bearer",
        "expires_in": jwt::TOKEN_TTL,
        "user": user
    })))
}

pub async fn me(
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<Value>> {
    let user = repository::find_by_id(&state.db, claims.sub)
        .await?
        .ok_or(AppError::Unauthorized("User no longer exists"))?;

    Ok(Json(json!({
        "user": user.public()?
    })))
}
