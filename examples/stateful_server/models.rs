//! Data models for the stateful server example
//!
//! This module defines the core data structures used for managing shared state
//! including user sessions, tasks, and statistics.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

/// Represents a user session with expiration tracking
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UserSession {
    /// Unique session identifier
    pub session_id: String,
    /// Username of the session owner
    pub username: String,
    /// User role (e.g., "user", "admin", "guest")
    pub role: String,
    /// Session creation timestamp
    pub created_at: u64,
    /// Last activity timestamp for expiration
    pub last_activity: u64,
    /// Session metadata
    pub metadata: HashMap<String, String>,
}

impl UserSession {
    /// Create a new user session
    pub fn new(username: String, role: String) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            session_id: Uuid::new_v4().to_string(),
            username,
            role,
            created_at: now,
            last_activity: now,
            metadata: HashMap::new(),
        }
    }

    /// Update last activity timestamp
    pub fn update_activity(&mut self) {
        self.last_activity = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    /// Check if session has expired (30 minutes of inactivity)
    pub fn is_expired(&self) -> bool {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        now - self.last_activity > 30 * 60 // 30 minutes
    }
}

/// Represents a task in the processing queue
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Task {
    /// Unique task identifier
    pub task_id: String,
    /// Associated session ID
    pub session_id: String,
    /// Type of task being performed
    pub task_type: String,
    /// Task priority level
    pub priority: TaskPriority,
    /// Task creation timestamp
    pub created_at: u64,
    /// Current task status
    pub status: TaskStatus,
    /// Task progress (0-100)
    pub progress: u8,
    /// Task result or error message
    pub result: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub enum TaskStatus {
    Pending,
    Processing,
    Completed,
    Failed,
}

impl Task {
    /// Create a new task
    pub fn new(session_id: String, task_type: String, priority: TaskPriority) -> Self {
        Self {
            task_id: Uuid::new_v4().to_string(),
            session_id,
            task_type,
            priority,
            created_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            status: TaskStatus::Pending,
            progress: 0,
            result: None,
        }
    }
}

/// Global server statistics
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ServerStatistics {
    /// Total number of operations performed
    pub total_operations: u64,
    /// Number of active user sessions
    pub active_sessions: usize,
    /// Number of pending tasks in queue
    pub pending_tasks: usize,
    /// Number of tasks currently processing
    pub processing_tasks: usize,
    /// Total tasks completed since server start
    pub completed_tasks: u64,
    /// Total tasks failed since server start
    pub failed_tasks: u64,
    /// Server start timestamp
    pub started_at: u64,
    /// Average task processing time (in seconds)
    pub avg_task_duration: f64,
}

/// Internal task queue structure
#[derive(Debug, Default)]
pub struct TaskQueue {
    /// Tasks waiting to be processed
    pub pending: Vec<Task>,
    /// Tasks currently being processed
    pub processing: HashMap<String, Task>,
    /// Recently completed tasks (kept for status queries)
    pub completed: Vec<Task>,
}
