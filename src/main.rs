mod database;
mod handlers;
mod models;
mod utils;

use axum::{
    routing::{get, delete, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use database::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize in-memory database
    let state: AppState = std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new()));

    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Create router with modular handlers
    let app = Router::new()
        // API routes
        .route("/api/tasks", get(handlers::get_tasks).post(handlers::create_task_handler))
        .route("/api/tasks/occurrences", get(handlers::get_task_occurrences))
        .route("/api/tasks/:id/complete", post(handlers::complete_task))
        .route("/api/tasks/:id", delete(handlers::delete_task_handler))
        // Serve static files
        .nest_service("/", ServeDir::new("dist").fallback(ServeDir::new("dist/index.html")))
        .layer(cors)
        .with_state(state);

    println!("🚀 Planner App starting on http://localhost:3030");
    println!("📁 Serving files from ./dist");
    println!("💾 Using in-memory database");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3030").await?;
    axum::serve(listener, app).await?;

    Ok(())
}