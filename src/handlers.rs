use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use crate::database::{AppState, create_task, get_all_tasks, update_task_completion, delete_task, generate_task_occurrences};
use crate::models::{CreateTaskRequest, Task};

/// Get all tasks
pub async fn get_tasks(
    State(state): State<AppState>,
) -> Json<Vec<Task>> {
    let tasks = get_all_tasks(&state);
    Json(tasks)
}

/// Get task occurrences for calendar view
pub async fn get_task_occurrences(
    State(state): State<AppState>,
) -> Json<Vec<crate::models::TaskOccurrence>> {
    let occurrences = generate_task_occurrences(&state);
    Json(occurrences)
}

/// Create a new task
pub async fn create_task_handler(
    State(state): State<AppState>,
    Json(task_data): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), (StatusCode, Json<serde_json::Value>)> {
    match create_task(&state, task_data) {
        Ok(task) => Ok((StatusCode::CREATED, Json(task))),
        Err(error) => Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": error})),
        )),
    }
}

/// Toggle task completion status
pub async fn complete_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Task>, (StatusCode, Json<serde_json::Value>)> {
    match update_task_completion(&state, &id) {
        Ok(task) => Ok(Json(task)),
        Err(error) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": error})),
        )),
    }
}

/// Delete a task
pub async fn delete_task_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    match delete_task(&state, &id) {
        Ok(()) => Ok(Json(serde_json::json!({"message": "Task deleted successfully"}))),
        Err(error) => Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": error})),
        )),
    }
}