# Planner App

A task management application built with Rust, HTML5, and Axum web framework.

## Features

- ✅ Create tasks with different frequencies (Daily, Weekly, Monthly, Fortnightly)
- ✅ View tasks in a clean, responsive interface
- ✅ Filter tasks by frequency
- ✅ Delete tasks
- ✅ Modern web-based UI
- ✅ RESTful API backend

## Architecture

### Backend (Rust + Axum)
- **Web Framework**: Axum with Tokio async runtime
- **Data Storage**: In-memory HashMap (easily replaceable with database)
- **API**: RESTful endpoints for CRUD operations
- **CORS**: Enabled for frontend communication

### Frontend (HTML5 + Vanilla JavaScript)
- **UI**: Modern, responsive design with gradient colors
- **Framework**: Vanilla JavaScript (no heavy dependencies)
- **API Communication**: Fetch API for REST calls
- **Styling**: Custom CSS with smooth animations

## Getting Started

### Prerequisites
- Rust (latest stable version)
- Modern web browser

### Running the Application

1. **Clone and build**:
   ```bash
   cargo build --release
   ```

2. **Run the application**:
   ```bash
   cargo run
   ```

3. **Open your browser**:
   Navigate to [http://localhost:3030](http://localhost:3030)

## API Endpoints

### Tasks
- `GET /api/tasks` - Get all tasks
- `POST /api/tasks` - Create a new task
- `DELETE /api/tasks/:id` - Delete a specific task

### Task Schema
```json
{
  "id": "string (UUID)",
  "title": "string",
  "description": "string (optional)",
  "frequency": "Daily|Weekly|Monthly|Fortnightly",
  "created_at": "ISO 8601 datetime",
  "updated_at": "ISO 8601 datetime"
}
```

## Usage

1. **Creating Tasks**:
   - Fill in the task title (required)
   - Add description (optional)
   - Select frequency (Daily, Weekly, Monthly, Fortnightly)
   - Click "Create Task"

2. **Viewing Tasks**:
   - All tasks are displayed in a list
   - Each task shows title, description, frequency, and creation date
   - Tasks are color-coded by frequency

3. **Filtering**:
   - Use filter buttons to view tasks by frequency
   - "All Tasks" shows everything

4. **Deleting Tasks**:
   - Click the "Delete" button on any task
   - Confirm deletion in the dialog

## Development

### Project Structure
```
planner-app/
├── src/
│   ├── main.rs          # Application entry point
│   ├── lib.rs           # Library module declarations
│   ├── models.rs        # Data structures and types
│   ├── handlers.rs      # HTTP request handlers
│   ├── database.rs       # Database operations
│   └── utils.rs         # Utility functions
├── dist/
│   ├── index.html       # Clean HTML structure
│   ├── styles.css       # All CSS styles
│   └── app.js          # All JavaScript functionality
├── Cargo.toml          # Rust dependencies
├── README.md           # This file
└── ARCHITECTURE.md       # Modular architecture guide
```

### Building
```bash
# Development build
cargo build

# Release build
cargo build --release
```

### Running
```bash
# Development mode with hot reload support
cargo run

# Or use the compiled binary
./target/debug/planner-app
```

## Future Enhancements

- [ ] Persistent database storage (PostgreSQL/SQLite)
- [ ] Task editing functionality
- [ ] Task completion tracking
- [ ] User authentication
- [ ] Task categories
- [ ] Due dates and reminders
- [ ] Mobile app version
- [ ] Data export/import

## Technologies Used

- **Backend**: Rust, Axum, Tokio, Serde
- **Frontend**: HTML5, CSS3, Vanilla JavaScript
- **Styling**: CSS Grid, Flexbox, CSS Animations
- **Build Tool**: Cargo (Rust)

## License

MIT License