use sqlx::{SqlitePool, Row};
use std::sync::Arc;
use crate::models::{Task, TaskOccurrence, TaskFrequency};
use crate::utils::{calculate_next_occurrence, naive_date_to_datetime};
use chrono::{Utc, Duration};

pub type AppState = Arc<SqlitePool>;

/// Initialize the database
pub async fn init_database() -> Result<AppState, sqlx::Error> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:planner.db".to_string());
    
    let pool = SqlitePool::connect(&database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    
    Ok(Arc::new(pool))
}

/// Create a new task in the database
pub async fn create_task(state: &AppState, task_data: crate::models::CreateTaskRequest) -> Result<Task, String> {
    // Validate input
    if task_data.title.trim().is_empty() {
        return Err("Title is required".to_string());
    }

    let now = Utc::now();
    let start_time = task_data.start_date.unwrap_or(now);
    let next_occurrence = calculate_next_occurrence(&task_data.frequency, start_time);

    let task_id = uuid::Uuid::new_v4().to_string();
    let frequency_str = serde_json::to_string(&task_data.frequency).unwrap();

    sqlx::query(
        r#"
        INSERT INTO tasks (id, title, description, frequency, created_at, updated_at, next_occurrence, is_completed)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        "#
    )
    .bind(&task_id)
    .bind(&task_data.title.trim())
    .bind(&task_data.description.as_ref().map(|s| s.trim()))
    .bind(&frequency_str)
    .bind(&now)
    .bind(&now)
    .bind(&next_occurrence)
    .bind(false)
    .execute(state.as_ref())
    .await
    .map_err(|e| format!("Failed to create task: {}", e))?;

    let task = Task {
        id: task_id,
        title: task_data.title.trim().to_string(),
        description: task_data.description.map(|s| s.trim().to_string()),
        frequency: task_data.frequency,
        created_at: now,
        updated_at: now,
        next_occurrence,
        is_completed: false,
    };

    Ok(task)
}

/// Get all tasks from the database
pub async fn get_all_tasks(state: &AppState) -> Result<Vec<Task>, String> {
    let rows = sqlx::query(
        "SELECT id, title, description, frequency, created_at, updated_at, next_occurrence, is_completed FROM tasks ORDER BY created_at DESC"
    )
    .fetch_all(state.as_ref())
    .await
    .map_err(|e| format!("Failed to fetch tasks: {}", e))?;

    let mut tasks = Vec::new();
    for row in rows {
        let frequency: TaskFrequency = serde_json::from_str(row.get("frequency"))
            .map_err(|e| format!("Failed to parse frequency: {}", e))?;
        
        tasks.push(Task {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            frequency,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            next_occurrence: row.get("next_occurrence"),
            is_completed: row.get("is_completed"),
        });
    }

    Ok(tasks)
}



/// Update task completion status
pub async fn update_task_completion(state: &AppState, id: &str) -> Result<Task, String> {
    let now = Utc::now();
    
    // First get the current task to calculate next occurrence
    let task_row = sqlx::query("SELECT frequency, is_completed FROM tasks WHERE id = ?1")
    .bind(id)
    .fetch_one(state.as_ref())
    .await
    .map_err(|_| "Task not found".to_string())?;

    let frequency: TaskFrequency = serde_json::from_str(task_row.get("frequency"))
        .map_err(|e| format!("Failed to parse frequency: {}", e))?;
    
    let new_is_completed: bool = task_row.get("is_completed");
    let new_is_completed = !new_is_completed;
    let new_next_occurrence = if !new_is_completed {
        calculate_next_occurrence(&frequency, now)
    } else {
        // Keep existing next_occurrence when marking as completed
        let existing = sqlx::query("SELECT next_occurrence FROM tasks WHERE id = ?1")
        .bind(id)
        .fetch_one(state.as_ref())
        .await
        .map_err(|_| "Failed to get existing next_occurrence".to_string())?;
        existing.get("next_occurrence")
    };

    sqlx::query("UPDATE tasks SET is_completed = ?1, updated_at = ?2, next_occurrence = ?3 WHERE id = ?4")
    .bind(new_is_completed)
    .bind(now)
    .bind(new_next_occurrence)
    .bind(id)
    .execute(state.as_ref())
    .await
    .map_err(|e| format!("Failed to update task: {}", e))?;

    // Get the updated task
    let updated_row = sqlx::query(
        "SELECT id, title, description, frequency, created_at, updated_at, next_occurrence, is_completed FROM tasks WHERE id = ?1"
    )
    .bind(id)
    .fetch_one(state.as_ref())
    .await
    .map_err(|e| format!("Failed to fetch updated task: {}", e))?;

    let updated_frequency: TaskFrequency = serde_json::from_str(updated_row.get("frequency"))
        .map_err(|e| format!("Failed to parse frequency: {}", e))?;

    Ok(Task {
        id: updated_row.get("id"),
        title: updated_row.get("title"),
        description: updated_row.get("description"),
        frequency: updated_frequency,
        created_at: updated_row.get("created_at"),
        updated_at: updated_row.get("updated_at"),
        next_occurrence: updated_row.get("next_occurrence"),
        is_completed: updated_row.get("is_completed"),
    })
}

/// Delete a task from the database
pub async fn delete_task(state: &AppState, id: &str) -> Result<(), String> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?1")
        .bind(id)
        .execute(state.as_ref())
        .await
        .map_err(|e| format!("Failed to delete task: {}", e))?;

    if result.rows_affected() > 0 {
        Ok(())
    } else {
        Err("Task not found".to_string())
    }
}

/// Generate task occurrences for calendar view
pub async fn generate_task_occurrences(state: &AppState) -> Result<Vec<TaskOccurrence>, String> {
    let tasks = get_all_tasks(state).await?;
    let mut occurrences = Vec::new();
    
    let now = Utc::now();
    let start_date = now.date_naive();
    let end_date = start_date + Duration::days(365); // Show one year ahead
    
    for task in tasks {
        // Generate occurrences for this task within date range
        let mut current_date = task.next_occurrence.date_naive();
        
        while current_date <= end_date {
            let datetime = naive_date_to_datetime(current_date, task.next_occurrence);
                
            if datetime.date_naive() >= start_date {
                occurrences.push(TaskOccurrence {
                    id: task.id.clone(),
                    title: task.title.clone(),
                    description: task.description.clone(),
                    frequency: task.frequency.clone(),
                    date: datetime,
                    task_id: task.id.clone(),
                });
            }
            
            // Move to next occurrence
            current_date = match task.frequency {
                TaskFrequency::Daily => current_date + Duration::days(1),
                TaskFrequency::Weekly => current_date + Duration::weeks(1),
                TaskFrequency::Monthly => current_date + Duration::days(30),
                TaskFrequency::Fortnightly => current_date + Duration::weeks(2),
            };
            
            // Prevent infinite loops
            if occurrences.len() > 1000 {
                break;
            }
        }
    }
    
    occurrences.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(occurrences)
}