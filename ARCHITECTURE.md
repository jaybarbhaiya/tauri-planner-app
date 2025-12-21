# Planner App - Modular Structure

This document describes the modular architecture of the Planner App codebase.

## 📁 Project Structure

```
planner-app/
├── src/
│   ├── main.rs          # Application entry point
│   ├── lib.rs           # Library module declarations
│   ├── models.rs        # Data structures and types
│   ├── handlers.rs      # HTTP request handlers
│   ├── database.rs       # Database operations
│   └── utils.rs         # Utility functions
├── dist/               # Frontend files
├── Cargo.toml          # Dependencies and configuration
└── README.md           # Project documentation
```

## 🏗️ Module Overview

### 📊 `models.rs`
Defines all data structures and types used throughout the application.

**Key Types:**
- `Task` - Main task entity with all fields
- `TaskFrequency` - Enum for repeat frequencies (daily, weekly, monthly, fortnightly)
- `CreateTaskRequest` - Request structure for task creation
- `TaskOccurrence` - Calendar view task occurrence structure

**Features:**
- Serialization/deserialization with serde
- Lowercase enum mapping for API compatibility

### 🔧 `utils.rs`
Contains utility functions and business logic helpers.

**Key Functions:**
- `calculate_next_occurrence()` - Calculates next occurrence based on frequency
- `naive_date_to_datetime()` - Safely converts NaiveDate to DateTime

**Benefits:**
- Reusable business logic
- Separation of concerns
- Easy testing of utility functions

### 🗄️ `database.rs`
Handles all database operations and state management.

**Key Functions:**
- `create_task()` - Create new task with validation
- `get_all_tasks()` - Retrieve all tasks
- `update_task_completion()` - Toggle task completion
- `delete_task()` - Remove task from database
- `generate_task_occurrences()` - Generate calendar view data

**Features:**
- Thread-safe in-memory storage using Arc<Mutex<>>
- Comprehensive error handling
- Efficient data operations

### 🌐 `handlers.rs`
Contains all HTTP request handlers for the REST API.

**Key Functions:**
- `get_tasks()` - GET /api/tasks
- `get_task_occurrences()` - GET /api/tasks/occurrences
- `create_task_handler()` - POST /api/tasks
- `complete_task()` - POST /api/tasks/:id/complete
- `delete_task_handler()` - DELETE /api/tasks/:id

**Features:**
- Clean separation of HTTP logic
- Consistent error responses
- Type-safe request handling

### 🚀 `main.rs`
Application entry point and server configuration.

**Responsibilities:**
- Initialize database state
- Configure CORS middleware
- Set up routing
- Start the web server

**Benefits:**
- Clean, minimal main file
- Clear application structure
- Easy to understand initialization

### 📚 `lib.rs`
Library module declarations and public API.

**Purpose:**
- Declare all modules
- Re-export common types
- Enable clean imports in main.rs

## 🔄 Module Dependencies

```
main.rs
├── database.rs (AppState)
├── handlers.rs (all handler functions)
├── models.rs (all types)
└── utils.rs (utility functions)

handlers.rs
├── database.rs (database operations)
├── models.rs (type definitions)
└── utils.rs (business logic)

database.rs
├── models.rs (Task structures)
└── utils.rs (date calculations)
```

## 🎯 Benefits of Modular Structure

### 🧹 **Maintainability**
- Each module has a single responsibility
- Easy to locate specific functionality
- Reduced cognitive load when working on features

### 🧪 **Testability**
- Modules can be tested independently
- Mock dependencies easily
- Focused unit tests

### 📈 **Scalability**
- New features can be added as separate modules
- Clear extension points
- Reduced merge conflicts

### 👥 **Team Collaboration**
- Different team members can work on different modules
- Clear ownership boundaries
- Reduced code conflicts

### 🔄 **Reusability**
- Database logic can be reused across handlers
- Utility functions available everywhere
- Type definitions centralized

## 🚀 Usage Examples

### Adding a New Handler
```rust
// 1. Add function to handlers.rs
pub async fn new_handler(
    State(state): State<AppState>,
    // ... implementation
) -> Result<Json<Response>, Error> {
    // ... handler logic
}

// 2. Add route in main.rs
.route("/api/new-endpoint", get(handlers::new_handler))
```

### Adding New Model
```rust
// 1. Add to models.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewModel {
    pub field: String,
    // ... other fields
}

// 2. Re-export in lib.rs
pub use models::NewModel;
```

### Adding New Utility
```rust
// 1. Add to utils.rs
pub fn new_utility(input: &str) -> Result<String, Error> {
    // ... implementation
}

// 2. Import where needed
use crate::utils::new_utility;
```

## 🔧 Configuration

### Cargo.toml Updates
```toml
[lib]
name = "planner_app"
path = "src/lib.rs"

[[bin]]
name = "planner-app"
path = "src/main.rs"
```

This structure enables both library usage and binary execution.

## 📝 Development Guidelines

1. **Single Responsibility**: Each module should have one clear purpose
2. **Minimal Dependencies**: Keep module dependencies minimal and explicit
3. **Clear APIs**: Provide clean, documented public interfaces
4. **Error Handling**: Use Result types consistently
5. **Testing**: Each module should be independently testable

This modular structure makes the codebase more maintainable, testable, and scalable while preserving all existing functionality.