use hmac::{Hmac, Mac};
use rand::Rng;
use redis::{AsyncCommands, Script, aio::ConnectionManager};
use sha2::Sha256;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

pub const OTP_TTL: u64 = 300;
const MAX_ATTEMPTS: u32 = 5;

type HmacSha256 = Hmac<Sha256>;

fn digest(secret: &str, value: &str) -> AppResult<String> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).map_err(|_| AppError::Internal)?;

    mac.update(value.as_bytes());

    Ok(hex::encode(mac.finalize().into_bytes()))
}

pub fn generate() -> String {
    format!("{:06}", rand::thread_rng().gen_range(0..1_000_000))
}

pub async fn rate_limit(
    connection: &mut ConnectionManager,
    email: &str,
    secret: &str,
) -> AppResult<()> {
    let key = format!("auth:rate:{}", digest(secret, email)?);

    let count: i64 = Script::new(
        r#"
        local count = redis.call('INCR', KEYS[1])
        if count == 1 then
            redis.call('EXPIRE', KEYS[1], 60)
        end
        return count
        "#,
    )
    .key(key)
    .invoke_async(connection)
    .await?;

    if count > 10 {
        return Err(AppError::TooManyRequests);
    }

    Ok(())
}

pub async fn create(
    connection: &mut ConnectionManager,
    user_id: Uuid,
    secret: &str,
    code: &str,
) -> AppResult<Uuid> {
    let challenge_id = Uuid::new_v4();

    let key = format!("auth:challenge:{challenge_id}");

    let hash = digest(secret, &format!("{challenge_id}:{code}"))?;

    redis::pipe()
        .atomic()
        .cmd("HSET")
        .arg(&key)
        .arg("user_id")
        .arg(user_id.to_string())
        .arg("hash")
        .arg(hash)
        .arg("attempts")
        .arg(0)
        .ignore()
        .cmd("EXPIRE")
        .arg(&key)
        .arg(OTP_TTL)
        .ignore()
        .query_async::<()>(connection)
        .await?;

    Ok(challenge_id)
}

pub async fn verify(
    connection: &mut ConnectionManager,
    challenge_id: Uuid,
    code: &str,
    secret: &str,
) -> AppResult<Uuid> {
    let key = format!("auth:challenge:{challenge_id}");

    let hash = digest(secret, &format!("{challenge_id}:{code}"))?;

    let result: String = Script::new(
        r#"
        local stored = redis.call('HGET', KEYS[1], 'hash')

        if not stored then
            return 'EXPIRED'
        end

        if stored ~= ARGV[1] then
            local attempts = redis.call(
                'HINCRBY', KEYS[1], 'attempts', 1
            )

            if attempts >= tonumber(ARGV[2]) then
                redis.call('DEL', KEYS[1])
                return 'LOCKED'
            end

            return 'INVALID'
        end

        local user = redis.call(
            'HGET', KEYS[1], 'user_id'
        )

        redis.call('DEL', KEYS[1])

        return user
        "#,
    )
    .key(key)
    .arg(hash)
    .arg(MAX_ATTEMPTS)
    .invoke_async(connection)
    .await?;

    match result.as_str() {
        "EXPIRED" => Err(AppError::Unauthorized("Challenge expired or already used")),
        "INVALID" => Err(AppError::Unauthorized("Incorrect verification code")),
        "LOCKED" => Err(AppError::TooManyRequests),
        _ => Uuid::parse_str(&result).map_err(|_| AppError::Internal),
    }
}

pub async fn store_dev_email(
    connection: &mut ConnectionManager,
    email: &str,
    challenge_id: Uuid,
    code: &str,
) -> AppResult<()> {
    let message = serde_json::json!({
        "recipient": email,
        "subject": "Login verification code",
        "code": code,
        "login_challenge_id": challenge_id,
        "sent_at": chrono::Utc::now()
    });

    let _: () = connection
        .set_ex("dev:email:latest", message.to_string(), OTP_TTL)
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otp_has_six_digits() {
        for _ in 0..100 {
            let code = generate();
            assert_eq!(code.len(), 6);
            assert!(code.bytes().all(|b| b.is_ascii_digit()));
        }
    }
}
