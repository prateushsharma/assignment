use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Role {
    Admin,
    Staff,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Staff => "STAFF",
        }
    }
}

#[derive(sqlx::FromRow)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicUser {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: Role,
}

impl User {
    pub fn public(&self) -> Result<PublicUser, crate::error::AppError> {
        let role = match self.role.as_str() {
            "ADMIN" => Role::Admin,
            "STAFF" => Role::Staff,
            _ => return Err(crate::error::AppError::Internal),
        };

        Ok(PublicUser {
            id: self.id,
            name: self.name.clone(),
            email: self.email.clone(),
            role,
        })
    }
}
