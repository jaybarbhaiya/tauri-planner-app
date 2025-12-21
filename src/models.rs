use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub frequency: TaskFrequency,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub next_occurrence: chrono::DateTime<chrono::Utc>,
    pub is_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskFrequency {
    Daily,
    Weekly,
    Monthly,
    Fortnightly,
}

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub frequency: TaskFrequency,
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize)]
pub struct TaskOccurrence {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub frequency: TaskFrequency,
    pub date: chrono::DateTime<chrono::Utc>,
    pub task_id: String,
}