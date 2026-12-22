use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub created_by: Uuid,
    pub assigned_to: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignTasksRequest {
    pub task_ids: Vec<Uuid>,
    pub assigned_to: Uuid,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StaffMember {
    pub id: Uuid,
    pub name: String,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct MyTasksResponse {
    pub user: Viewer,
    pub tasks: Vec<AssignedTask>,
    pub summary: Summary,
    pub cache: CacheMetadata,
}
#[derive(Debug, Serialize)]
pub struct Viewer {
    pub email: String,
    pub role: String,
}
#[derive(Debug, Serialize)]
pub struct AssignedTask {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}
#[derive(Debug, Serialize)]
pub struct Summary {
    pub total_assigned_tasks: usize,
}
#[derive(Debug, Serialize)]
pub struct CacheMetadata {
    pub hit: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateTask {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
}
