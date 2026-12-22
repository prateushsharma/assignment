use std::time::Duration;

use redis::{AsyncCommands, aio::ConnectionManager};
use tokio::time::timeout;
use uuid::Uuid;

use super::model::Task;

const CACHE_TTL_SECONDS: u64 = 60;
const CACHE_TIMEOUT: Duration = Duration::from_millis(500);

pub fn key(user_id: Uuid, version: i64) -> String {
    format!("tasks:user:{user_id}:v{version}")
}

pub async fn get(connection: &mut ConnectionManager, cache_key: &str) -> Option<Vec<Task>> {
    let result = timeout(
        CACHE_TIMEOUT,
        connection.get::<_, Option<String>>(cache_key),
    )
    .await;

    match result {
        Ok(Ok(Some(payload))) => match serde_json::from_str::<Vec<Task>>(&payload) {
            Ok(tasks) => Some(tasks),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "Invalid task cache payload"
                );
                None
            }
        },
        Ok(Ok(None)) => None,
        Ok(Err(error)) => {
            tracing::warn!(%error, "Task cache read failed");
            None
        }
        Err(_) => {
            tracing::warn!("Task cache read timed out");
            None
        }
    }
}

pub async fn set(connection: &mut ConnectionManager, cache_key: &str, tasks: &[Task]) {
    let payload = match serde_json::to_string(tasks) {
        Ok(payload) => payload,
        Err(error) => {
            tracing::warn!(
                %error,
                "Task cache serialization failed"
            );
            return;
        }
    };

    let result = timeout(
        CACHE_TIMEOUT,
        connection.set_ex::<_, _, ()>(cache_key, payload, CACHE_TTL_SECONDS),
    )
    .await;

    match result {
        Ok(Ok(())) => {}
        Ok(Err(error)) => {
            tracing::warn!(%error, "Task cache write failed");
        }
        Err(_) => {
            tracing::warn!("Task cache write timed out");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_keys_are_user_specific() {
        let first = Uuid::new_v4();
        let second = Uuid::new_v4();

        assert_ne!(key(first, 1), key(second, 1));
    }

    #[test]
    fn cache_keys_change_after_assignment() {
        let user = Uuid::new_v4();

        assert_ne!(key(user, 1), key(user, 2));
    }
}
