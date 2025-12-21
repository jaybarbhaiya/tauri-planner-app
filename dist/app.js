// Configuration and State
const API_BASE = 'http://localhost:3030/api';

let tasks = [];
let taskOccurrences = [];
let currentFilter = 'all';
let currentView = 'list';
let currentDate = new Date();
let currentModalTask = null;

// DOM elements
const taskForm = document.getElementById('taskForm');
const taskList = document.getElementById('taskList');
const listView = document.getElementById('listView');
const calendarView = document.getElementById('calendarView');
const listViewBtn = document.getElementById('listViewBtn');
const calendarViewBtn = document.getElementById('calendarViewBtn');
const taskFilters = document.getElementById('taskFilters');
const taskModal = document.getElementById('taskModal');

// Application Initialization
document.addEventListener('DOMContentLoaded', () => {
    loadTasks();
    loadTaskOccurrences();
    setupEventListeners();
    
    // Set today's date as default for date picker
    const today = new Date().toISOString().split('T')[0];
    document.getElementById('start_date').value = today;
});

// Event Listeners
function setupEventListeners() {
    // Form submission
    taskForm.addEventListener('submit', handleCreateTask);
    
    // Filter buttons
    document.querySelectorAll('.filter-btn').forEach(btn => {
        btn.addEventListener('click', handleFilterChange);
    });
}

// View Switching Functions
function showListView() {
    currentView = 'list';
    listView.classList.remove('hidden');
    calendarView.classList.add('hidden');
    listViewBtn.classList.add('active');
    calendarViewBtn.classList.remove('active');
    taskFilters.style.display = 'flex';
}

function showCalendarView() {
    currentView = 'calendar';
    listView.classList.add('hidden');
    calendarView.classList.remove('hidden');
    listViewBtn.classList.remove('active');
    calendarViewBtn.classList.add('active');
    taskFilters.style.display = 'none';
    renderCalendar();
}

// Calendar Navigation Functions
function previousMonth() {
    currentDate.setMonth(currentDate.getMonth() - 1);
    renderCalendar();
}

function nextMonth() {
    currentDate.setMonth(currentDate.getMonth() + 1);
    renderCalendar();
}

// Calendar Rendering Function
function renderCalendar() {
    const year = currentDate.getFullYear();
    const month = currentDate.getMonth();
    
    // Update month/year display
    const monthNames = ['January', 'February', 'March', 'April', 'May', 'June',
                      'July', 'August', 'September', 'October', 'November', 'December'];
    document.getElementById('currentMonth').textContent = `${monthNames[month]} ${year}`;
    
    // Create calendar grid
    const firstDay = new Date(year, month, 1).getDay();
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    const daysInPrevMonth = new Date(year, month, 0).getDate();
    
    let html = '';
    
    // Add weekday headers
    const weekdays = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    weekdays.forEach(day => {
        html += `<div class="calendar-weekday">${day}</div>`;
    });
    
    // Add previous month's trailing days
    for (let i = firstDay - 1; i >= 0; i--) {
        html += `<div class="calendar-day other-month">
            <div class="calendar-day-number">${daysInPrevMonth - i}</div>
        </div>`;
    }
    
    // Add current month's days
    const today = new Date();
    for (let day = 1; day <= daysInMonth; day++) {
        const isToday = year === today.getFullYear() && 
                      month === today.getMonth() && 
                      day === today.getDate();
        
        const dateStr = `${year}-${String(month + 1).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
        const dayTasks = taskOccurrences.filter(task => {
            const taskDate = new Date(task.date);
            return taskDate.getFullYear() === year &&
                   taskDate.getMonth() === month &&
                   taskDate.getDate() === day;
        });
        
        html += `<div class="calendar-day ${isToday ? 'today' : ''}" data-date="${dateStr}">
            <div class="calendar-day-number">${day}</div>
            <div class="calendar-tasks">`;
        
        dayTasks.slice(0, 3).forEach(task => {
            const originalTask = tasks.find(t => t.id === task.task_id);
            const isCompleted = originalTask && originalTask.is_completed;
            html += `<div class="calendar-task ${task.frequency} ${isCompleted ? 'completed' : ''}" 
                     title="${task.title} (Click to ${isCompleted ? 'uncomplete' : 'complete'})" 
                     onclick="handleCalendarTaskClick('${task.task_id}', '${dateStr}')">${task.title}</div>`;
        });
        
        if (dayTasks.length > 3) {
            html += `<div class="calendar-task" style="background: #6c757d">+${dayTasks.length - 3} more</div>`;
        }
        
        html += `</div></div>`;
    }
    
    // Add next month's leading days to complete the grid
    const totalCells = firstDay + daysInMonth;
    const nextMonthDays = totalCells % 7 === 0 ? 0 : 7 - (totalCells % 7);
    for (let day = 1; day <= nextMonthDays; day++) {
        html += `<div class="calendar-day other-month">
            <div class="calendar-day-number">${day}</div>
        </div>`;
    }
    
    document.getElementById('calendarGrid').innerHTML = html;
}

// Task Management Functions
async function handleCreateTask(e) {
    e.preventDefault();
    
    const formData = new FormData(taskForm);
    const title = formData.get('title').trim();
    const description = formData.get('description').trim() || null;
    const frequency = formData.get('frequency');
    const start_date = formData.get('start_date');

    if (!title || !frequency || !start_date) {
        alert('Please fill in all required fields');
        return;
    }

    // Date picker returns YYYY-MM-DD format, convert to ISO
    const startDate = new Date(start_date + 'T00:00:00').toISOString();



    try {
        const response = await fetch(`${API_BASE}/tasks`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({
                title,
                description,
                frequency,
                start_date: startDate
            })
        });

        if (!response.ok) {
            let errorMessage = 'Failed to create task';
            try {
                const error = await response.json();
                errorMessage = error.error || errorMessage;
            } catch (e) {
                errorMessage = response.statusText || errorMessage;
            }
            throw new Error(errorMessage);
        }

        taskForm.reset();
        loadTasks();
        loadTaskOccurrences();
        if (currentView === 'calendar') {
            renderCalendar();
        }
    } catch (error) {
        console.error('Error creating task:', error);
        alert('Failed to create task: ' + error.message);
    }
}

async function loadTasks() {
    try {
        taskList.innerHTML = '<div class="loading">Loading tasks...</div>';
        const response = await fetch(`${API_BASE}/tasks`);
        
        if (!response.ok) {
            throw new Error('Failed to load tasks');
        }
        
        tasks = await response.json();
        renderTasks();
    } catch (error) {
        console.error('Error loading tasks:', error);
        taskList.innerHTML = '<div class="empty-state"><h3>Error loading tasks</h3><p>Please try again later.</p></div>';
    }
}

async function loadTaskOccurrences() {
    try {
        const response = await fetch(`${API_BASE}/tasks/occurrences`);
        
        if (!response.ok) {
            throw new Error('Failed to load task occurrences');
        }
        
        taskOccurrences = await response.json();
    } catch (error) {
        console.error('Error loading task occurrences:', error);
    }
}

async function handleMarkTaskDone(taskId) {
    try {
        const response = await fetch(`${API_BASE}/tasks/${taskId}/complete`, {
            method: 'POST'
        });

        if (!response.ok) {
            let errorMessage = 'Failed to mark task';
            try {
                const error = await response.json();
                errorMessage = error.error || errorMessage;
            } catch (e) {
                errorMessage = response.statusText || errorMessage;
            }
            throw new Error(errorMessage);
        }

        loadTasks();
        loadTaskOccurrences();
        if (currentView === 'calendar') {
            renderCalendar();
        }
    } catch (error) {
        console.error('Error marking task:', error);
        alert('Failed to mark task: ' + error.message);
    }
}

async function handleDeleteTask(taskId) {
    if (!confirm('Are you sure you want to delete this task? This will remove all future occurrences.')) {
        return;
    }

    try {
        const response = await fetch(`${API_BASE}/tasks/${taskId}`, {
            method: 'DELETE'
        });

        if (!response.ok) {
            let errorMessage = 'Failed to delete task';
            try {
                const error = await response.json();
                errorMessage = error.error || errorMessage;
            } catch (e) {
                errorMessage = response.statusText || errorMessage;
            }
            throw new Error(errorMessage);
        }

        loadTasks();
        loadTaskOccurrences();
        if (currentView === 'calendar') {
            renderCalendar();
        }
    } catch (error) {
        console.error('Error deleting task:', error);
        alert('Failed to delete task: ' + error.message);
    }
}

function handleCalendarTaskClick(taskId, date) {
    const task = tasks.find(t => t.id === taskId);
    if (!task) return;
    
    if (task.is_completed) {
        if (confirm(`Mark this task as incomplete? This will show it as active in future occurrences.`)) {
            handleMarkTaskDone(taskId);
        }
    } else {
        if (confirm(`Mark this task as complete for ${date}?`)) {
            handleMarkTaskDone(taskId);
        }
    }
}

function deleteTaskFromCalendar(taskId, date) {
    if (!confirm(`Delete this repeating task? This will remove all future occurrences after ${date}.`)) {
        return;
    }
    handleDeleteTask(taskId);
}

// Filter and Rendering Functions
function handleFilterChange(e) {
    const filter = e.target.dataset.filter;
    currentFilter = filter;
    
    // Update active button
    document.querySelectorAll('.filter-btn').forEach(btn => btn.classList.remove('active'));
    e.target.classList.add('active');
    
    renderTasks();
}

function renderTasks() {
    const filteredTasks = currentFilter === 'all' 
        ? tasks 
        : tasks.filter(task => task.frequency === currentFilter);

    if (filteredTasks.length === 0) {
        taskList.innerHTML = `
            <div class="empty-state">
                <h3>No tasks found</h3>
                <p>${currentFilter === 'all' ? 'Create your first task to get started!' : `No ${currentFilter} tasks found.`}</p>
            </div>
        `;
        return;
    }

    taskList.innerHTML = filteredTasks.map(task => `
        <div class="task-item ${task.is_completed ? 'task-completed' : ''}" onclick="showTaskDetails('${task.id}')">
            <div class="task-header">
                <div>
                    <div class="task-title ${task.is_completed ? 'completed' : ''}">${escapeHtml(task.title)}</div>
                    <span class="task-frequency frequency-${task.frequency}">${task.frequency}</span>
                </div>
            </div>
            
            ${task.description ? `<div class="task-description ${task.is_completed ? 'completed' : ''}">${escapeHtml(task.description)}</div>` : ''}
            
            <div class="task-meta">
                Created: ${new Date(task.created_at).toLocaleDateString()}
                ${task.updated_at !== task.created_at ? `• Updated: ${new Date(task.updated_at).toLocaleDateString()}` : ''}
                ${task.next_occurrence ? `• Next: ${new Date(task.next_occurrence).toLocaleDateString()}` : ''}
                ${task.is_completed ? `• <strong style="color: #28a745;">Completed</strong>` : ''}
            </div>
            
            <div class="task-actions" onclick="event.stopPropagation()">
                <button class="btn-done ${task.is_completed ? 'completed' : ''}" 
                        onclick="handleMarkTaskDone('${task.id}')"
                        title="${task.is_completed ? 'Mark as incomplete' : 'Mark as done'}">
                    ${task.is_completed ? '↩️ Undo' : '✓ Done'}
                </button>
                <button class="btn-delete" onclick="handleDeleteTask('${task.id}')">Delete Task</button>
            </div>
        </div>
    `).join('');
}

// Modal Functions
function showTaskDetails(taskId) {
    const task = tasks.find(t => t.id === taskId);
    if (!task) return;
    
    currentModalTask = task;
    
    document.getElementById('modalTaskTitle').textContent = task.title;
    document.getElementById('modalTaskDescription').textContent = task.description || 'No description available';
    document.getElementById('modalTaskFrequency').textContent = task.frequency;
    document.getElementById('modalTaskCreated').textContent = new Date(task.created_at).toLocaleDateString();
    document.getElementById('modalTaskNextOccurrence').textContent = new Date(task.next_occurrence).toLocaleDateString();
    document.getElementById('modalTaskStatus').textContent = task.is_completed ? 'Completed' : 'Active';
    
    const completeBtn = document.getElementById('modalCompleteBtn');
    if (task.is_completed) {
        completeBtn.textContent = 'Mark as Incomplete';
        completeBtn.className = 'btn btn-secondary';
    } else {
        completeBtn.textContent = 'Mark as Done';
        completeBtn.className = 'btn';
    }
    
    taskModal.classList.remove('hidden');
}

function closeTaskModal() {
    taskModal.classList.add('hidden');
    currentModalTask = null;
}

function handleModalMarkDone() {
    if (!currentModalTask) return;
    handleMarkTaskDone(currentModalTask.id);
    closeTaskModal();
}

function handleModalDelete() {
    if (!currentModalTask) return;
    if (confirm('Are you sure you want to delete this task? This will remove all future occurrences.')) {
        handleDeleteTask(currentModalTask.id);
        closeTaskModal();
    }
}

// Click outside modal to close
window.onclick = function(event) {
    if (event.target === taskModal) {
        closeTaskModal();
    }
}

// Utility Function
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}