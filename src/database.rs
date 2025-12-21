use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::models::{Task, TaskOccurrence, TaskFrequency};
use crate::utils::{calculate_next_occurrence, naive_date_to_datetime};
use chrono::{Utc, Duration};

pub type AppState = Arc<Mutex<HashMap<String, Task>>>;

/// Create a new task in the database
pub fn create_task(state: &AppState, task_data: crate::models::CreateTaskRequest) -> Result<Task, String> {
    // Validate input
    if task_data.title.trim().is_empty() {
        return Err("Title is required".to_string());
    }

    let now = Utc::now();
    let start_time = task_data.start_date.unwrap_or(now);
    let next_occurrence = calculate_next_occurrence(&task_data.frequency, start_time);

    let task = Task {
        id: uuid::Uuid::new_v4().to_string(),
        title: task_data.title.trim().to_string(),
        description: task_data.description.map(|s| s.trim().to_string()),
        frequency: task_data.frequency,
        created_at: now,
        updated_at: now,
        next_occurrence,
        is_completed: false,
    };

    let mut tasks = state.lock().unwrap();
    tasks.insert(task.id.clone(), task.clone());

    Ok(task)
}

/// Get all tasks from the database
pub fn get_all_tasks(state: &AppState) -> Vec<Task> {
    let tasks = state.lock().unwrap();
    tasks.values().cloned().collect()
}



/// Update task completion status
pub fn update_task_completion(state: &AppState, id: &str) -> Result<Task, String> {
    let mut tasks = state.lock().unwrap();
    
    if let Some(task) = tasks.get_mut(id) {
        task.is_completed = !task.is_completed; // Toggle completion
        task.updated_at = Utc::now();
        
        // If marking as complete, calculate next occurrence
        if !task.is_completed {
            task.next_occurrence = calculate_next_occurrence(&task.frequency, task.updated_at);
        }
        
        Ok(task.clone())
    } else {
        Err("Task not found".to_string())
    }
}

/// Delete a task from the database
pub fn delete_task(state: &AppState, id: &str) -> Result<(), String> {
    let mut tasks = state.lock().unwrap();
    
    if tasks.remove(id).is_some() {
        Ok(())
    } else {
        Err("Task not found".to_string())
    }
}

/// Generate task occurrences for calendar view
pub fn generate_task_occurrences(state: &AppState) -> Vec<TaskOccurrence> {
    let tasks = state.lock().unwrap();
    let mut occurrences = Vec::new();
    
    let now = Utc::now();
    let start_date = now.date_naive();
    let end_date = start_date + Duration::days(365); // Show one year ahead
    
    for task in tasks.values() {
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
    occurrences
}