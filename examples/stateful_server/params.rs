//! Parameter structures for stateful server tools
//!
//! This module defines the input parameter structures for all tools
//! provided by the stateful server example.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Parameters for creating a user session
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct CreateSessionParams {
    /// Username for the new session
    pub username: String,
    /// User role (user, admin, guest)
    #[serde(default = "default_role")]
    pub role: String,
}

fn default_role() -> String {
    "user".to_string()
}

/// Parameters for updating a user session
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct UpdateSessionParams {
    /// Session ID to update
    pub session_id: String,
    /// Optional new username
    pub username: Option<String>,
    /// Optional new role
    pub role: Option<String>,
    /// Optional metadata key-value pairs to add
    pub metadata: Option<HashMap<String, String>>,
}

/// Parameters for queuing a new task
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct QueueTaskParams {
    /// Session ID that owns this task
    pub session_id: String,
    /// Type of task to perform
    pub task_type: String,
    /// Task priority level
    #[serde(default = "default_priority")]
    pub priority: String,
}

fn default_priority() -> String {
    "medium".to_string()
}

/// Parameters for processing tasks
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ProcessTasksParams {
    /// Maximum number of tasks to process
    #[serde(default = "default_max_tasks")]
    pub max_tasks: usize,
    /// Session ID to filter tasks (optional)
    pub session_id: Option<String>,
}

fn default_max_tasks() -> usize {
    5
}

/// Parameters for getting session information
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetSessionParams {
    /// Session ID to retrieve
    pub session_id: String,
}

/// Parameters for task status queries
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct GetTaskStatusParams {
    /// Task ID to query
    pub task_id: String,
}

/// Parameters for listing tasks
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ListTasksParams {
    /// Optional session ID to filter tasks by owner
    pub session_id: Option<String>,
}
