//! Stateful service implementation
//!
//! This module contains the main StatefulService struct and all tool implementations
//! demonstrating advanced shared state management patterns.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerInfo},
    tool_handler,
};
use serde_json::json;

use super::{models::*, params::*};

/// Main stateful service demonstrating multiple shared state patterns
#[derive(Clone)]
pub struct StatefulService {
    /// Active user sessions (session_id -> session data)
    sessions: Arc<Mutex<HashMap<String, UserSession>>>,

    /// Task queue with pending and processing tasks
    task_queue: Arc<Mutex<TaskQueue>>,

    /// Global server statistics
    statistics: Arc<Mutex<ServerStatistics>>,

    /// Server start time for uptime calculations
    start_time: Arc<Instant>,

    /// Tool router for MCP tool discovery and routing
    tool_router: ToolRouter<Self>,
}

impl StatefulService {
    /// Create a new StatefulService with empty state
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
            task_queue: Arc::new(Mutex::new(TaskQueue::default())),
            statistics: Arc::new(Mutex::new(ServerStatistics {
                started_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs(),
                ..Default::default()
            })),
            start_time: Arc::new(Instant::now()),
            tool_router: Self::tool_router(),
        }
    }

    /// Clean up expired sessions and old completed tasks
    pub async fn cleanup(&self) {
        // Clean up expired sessions
        {
            let mut sessions = self.sessions.lock().await;
            sessions.retain(|_, session| !session.is_expired());
        }

        // Clean up old completed tasks (keep last 50)
        {
            let mut queue = self.task_queue.lock().await;
            if queue.completed.len() > 50 {
                let drain_count = queue.completed.len() - 50;
                queue.completed.drain(0..drain_count);
            }
        }

        // Update statistics
        self.update_statistics().await;
    }

    /// Update global statistics with current state
    pub async fn update_statistics(&self) {
        let sessions = self.sessions.lock().await;
        let queue = self.task_queue.lock().await;
        let mut stats = self.statistics.lock().await;

        stats.active_sessions = sessions.len();
        stats.pending_tasks = queue.pending.len();
        stats.processing_tasks = queue.processing.len();
    }
}

impl Default for StatefulService {
    fn default() -> Self {
        Self::new()
    }
}

/// Implement the ServerHandler trait for MCP protocol compliance
#[tool_handler]
impl ServerHandler for StatefulService {
    /// Get server information and capabilities
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "A stateful MCP server demonstrating advanced shared state management patterns. \
                 Provides tools for session management, task queue processing, and server statistics."
                    .to_string(),
            ),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            ..Default::default()
        }
    }
}

#[rmcp::tool_router]
impl StatefulService {
    /// Create a new user session
    ///
    /// Creates a new user session with a unique ID and default settings.
    /// Sessions automatically expire after 30 minutes of inactivity.
    #[rmcp::tool(description = "Create a new user session with unique ID")]
    pub async fn create_session(
        &self,
        Parameters(params): Parameters<CreateSessionParams>,
    ) -> Result<CallToolResult, ErrorData> {
        // Create new session
        let mut session = UserSession::new(params.username.clone(), params.role);
        session.update_activity();

        // Store session
        {
            let mut sessions = self.sessions.lock().await;
            sessions.insert(session.session_id.clone(), session.clone());
        }

        // Update statistics
        {
            let mut stats = self.statistics.lock().await;
            stats.total_operations += 1;
        }
        self.update_statistics().await;

        let response = json!({
            "session_id": session.session_id,
            "username": session.username,
            "role": session.role,
            "created_at": session.created_at,
            "message": "Session created successfully"
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Update an existing user session
    ///
    /// Updates user session data and refreshes the activity timestamp.
    /// Returns error if session doesn't exist.
    #[rmcp::tool(description = "Update existing user session data")]
    pub async fn update_session(
        &self,
        Parameters(params): Parameters<UpdateSessionParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut sessions = self.sessions.lock().await;

        let session = sessions.get_mut(&params.session_id);
        let session = match session {
            Some(session) => session,
            None => {
                return Err(ErrorData::invalid_request(
                    format!("Session not found: {}", params.session_id),
                    None,
                ));
            }
        };

        // Update session fields
        if let Some(username) = params.username {
            session.username = username;
        }
        if let Some(role) = params.role {
            session.role = role;
        }
        if let Some(metadata) = params.metadata {
            for (key, value) in metadata {
                session.metadata.insert(key, value);
            }
        }

        session.update_activity();

        // Update statistics
        {
            let mut stats = self.statistics.lock().await;
            stats.total_operations += 1;
        }

        let response = json!({
            "session_id": session.session_id,
            "username": session.username,
            "role": session.role,
            "last_activity": session.last_activity,
            "metadata": session.metadata,
            "message": "Session updated successfully"
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Queue a new task for processing
    ///
    /// Adds a new task to the processing queue with specified priority.
    /// Tasks are processed in priority order (Critical > High > Medium > Low).
    #[rmcp::tool(description = "Queue a new task for processing")]
    pub async fn queue_task(
        &self,
        Parameters(params): Parameters<QueueTaskParams>,
    ) -> Result<CallToolResult, ErrorData> {
        // Validate session exists
        {
            let sessions = self.sessions.lock().await;
            if !sessions.contains_key(&params.session_id) {
                return Err(ErrorData::invalid_request(
                    format!("Session not found: {}", params.session_id),
                    None,
                ));
            }
        }

        // Parse priority
        let priority = match params.priority.to_lowercase().as_str() {
            "low" => TaskPriority::Low,
            "medium" => TaskPriority::Medium,
            "high" => TaskPriority::High,
            "critical" => TaskPriority::Critical,
            _ => TaskPriority::Medium, // Default fallback
        };

        // Create task
        let task_type = params.task_type.clone();
        let task = Task::new(params.session_id.clone(), task_type.clone(), priority);
        let task_id = task.task_id.clone();

        // Add to queue with priority ordering
        {
            let mut queue = self.task_queue.lock().await;

            // Insert task in priority order
            let insert_pos = match task.priority {
                TaskPriority::Critical => 0,
                TaskPriority::High => queue
                    .pending
                    .iter()
                    .position(|t| {
                        matches!(
                            t.priority,
                            TaskPriority::Critical | TaskPriority::Medium | TaskPriority::Low
                        )
                    })
                    .unwrap_or(queue.pending.len()),
                TaskPriority::Medium => queue
                    .pending
                    .iter()
                    .position(|t| matches!(t.priority, TaskPriority::Low))
                    .unwrap_or(queue.pending.len()),
                TaskPriority::Low => queue.pending.len(),
            };

            queue.pending.insert(insert_pos, task);
        }

        // Update statistics
        {
            let mut stats = self.statistics.lock().await;
            stats.total_operations += 1;
        }
        self.update_statistics().await;

        let response = json!({
            "task_id": task_id,
            "session_id": params.session_id,
            "task_type": task_type,
            "priority": params.priority,
            "status": "queued",
            "message": "Task queued successfully"
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Process tasks from the queue
    ///
    /// Simulates processing tasks from the pending queue.
    /// Updates task status and maintains priority ordering.
    #[rmcp::tool(description = "Process pending tasks from the queue")]
    pub async fn process_tasks(
        &self,
        Parameters(params): Parameters<ProcessTasksParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut processed_tasks = Vec::new();
        let max_tasks = params.max_tasks.min(10); // Cap at 10 for demo purposes

        for _ in 0..max_tasks {
            let task = {
                let mut queue = self.task_queue.lock().await;

                // Get next task respecting session filter
                let task_index = if let Some(ref session_filter) = params.session_id {
                    queue
                        .pending
                        .iter()
                        .position(|t| t.session_id == *session_filter)
                } else {
                    Some(0) // First task if no session filter
                };

                match task_index {
                    Some(index) => Some(queue.pending.remove(index)),
                    None => None, // No more matching tasks
                }
            };

            let mut task = match task {
                Some(task) => task,
                None => break, // No more tasks to process
            };

            // Move task to processing
            {
                let mut queue = self.task_queue.lock().await;
                task.status = TaskStatus::Processing;
                task.progress = 10;
                queue.processing.insert(task.task_id.clone(), task.clone());
            }

            // Simulate processing time (in real scenario, this would be actual work)
            tokio::time::sleep(Duration::from_millis(100)).await;

            // Mark as completed
            {
                let mut queue = self.task_queue.lock().await;
                queue.processing.remove(&task.task_id);

                task.status = TaskStatus::Completed;
                task.progress = 100;
                task.result = Some(format!("Successfully processed {}", task.task_type));

                queue.completed.push(task.clone());
            }

            processed_tasks.push(task);
        }

        // Update statistics
        {
            let mut stats = self.statistics.lock().await;
            stats.total_operations += 1;
            stats.completed_tasks += processed_tasks.len() as u64;
        }
        self.update_statistics().await;

        let response = json!({
            "processed_tasks": processed_tasks.len(),
            "tasks": processed_tasks.iter().map(|t| {
                json!({
                    "task_id": t.task_id,
                    "session_id": t.session_id,
                    "task_type": t.task_type,
                    "status": t.status,
                    "result": t.result
                })
            }).collect::<Vec<_>>(),
            "message": format!("Processed {} tasks successfully", processed_tasks.len())
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Get information about a specific session
    ///
    /// Retrieves detailed information about a user session.
    /// Returns error if session doesn't exist.
    #[rmcp::tool(description = "Get detailed information about a user session")]
    pub async fn get_session(
        &self,
        Parameters(params): Parameters<GetSessionParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let sessions = self.sessions.lock().await;

        let session = sessions.get(&params.session_id);
        let session = match session {
            Some(session) => session,
            None => {
                return Err(ErrorData::invalid_request(
                    format!("Session not found: {}", params.session_id),
                    None,
                ));
            }
        };

        // Get associated tasks
        let queue = self.task_queue.lock().await;
        let pending_tasks = queue
            .pending
            .iter()
            .filter(|t| t.session_id == params.session_id)
            .count();
        let processing_tasks = queue
            .processing
            .values()
            .filter(|t| t.session_id == params.session_id)
            .count();
        let completed_tasks = queue
            .completed
            .iter()
            .filter(|t| t.session_id == params.session_id)
            .count();

        let response = json!({
            "session": session,
            "task_counts": {
                "pending": pending_tasks,
                "processing": processing_tasks,
                "completed": completed_tasks
            },
            "is_expired": session.is_expired()
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Get status of a specific task
    ///
    /// Retrieves current status, progress, and result of a task.
    /// Works for pending, processing, and completed tasks.
    #[rmcp::tool(description = "Get status and progress of a specific task")]
    pub async fn get_task_status(
        &self,
        Parameters(params): Parameters<GetTaskStatusParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let queue = self.task_queue.lock().await;

        // Search in pending tasks
        if let Some(task) = queue.pending.iter().find(|t| t.task_id == params.task_id) {
            let response = serde_json::to_string_pretty(task).unwrap();
            return Ok(CallToolResult::success(vec![rmcp::model::Content::text(
                response,
            )]));
        }

        // Search in processing tasks
        if let Some(task) = queue.processing.get(&params.task_id) {
            let response = serde_json::to_string_pretty(task).unwrap();
            return Ok(CallToolResult::success(vec![rmcp::model::Content::text(
                response,
            )]));
        }

        // Search in completed tasks (search from newest)
        if let Some(task) = queue
            .completed
            .iter()
            .rev()
            .find(|t| t.task_id == params.task_id)
        {
            let response = serde_json::to_string_pretty(task).unwrap();
            return Ok(CallToolResult::success(vec![rmcp::model::Content::text(
                response,
            )]));
        }

        Err(ErrorData::invalid_request(
            format!("Task not found: {}", params.task_id),
            None,
        ))
    }

    /// Get current server statistics
    ///
    /// Returns comprehensive server statistics including active sessions,
    /// queue status, and performance metrics.
    #[rmcp::tool(description = "Get comprehensive server statistics and status")]
    pub async fn get_statistics(&self) -> Result<CallToolResult, ErrorData> {
        self.cleanup().await;

        let stats = self.statistics.lock().await;
        let uptime = self.start_time.elapsed().as_secs();

        let response = json!({
            "uptime_seconds": uptime,
            "statistics": *stats,
            "server_info": {
                "version": "stateful_server_example",
                "started_at": stats.started_at,
                "uptime_formatted": format!("{}h {}m {}s",
                    uptime / 3600,
                    (uptime % 3600) / 60,
                    uptime % 60)
            }
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// List all active sessions
    ///
    /// Returns a list of all currently active user sessions.
    /// Useful for monitoring and debugging.
    #[rmcp::tool(description = "List all active user sessions")]
    pub async fn list_sessions(&self) -> Result<CallToolResult, ErrorData> {
        self.cleanup().await;

        let sessions = self.sessions.lock().await;
        let session_list: Vec<_> = sessions.values().cloned().collect();

        let response = json!({
            "active_sessions": session_list.len(),
            "sessions": session_list
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// List tasks in queue by status
    ///
    /// Returns tasks grouped by their current status (pending, processing, completed).
    /// Optional session_id parameter filters tasks by owner.
    #[rmcp::tool(description = "List tasks in queue grouped by status")]
    pub async fn list_tasks(
        &self,
        Parameters(params): Parameters<ListTasksParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let queue = self.task_queue.lock().await;

        let pending: Vec<_> = queue
            .pending
            .iter()
            .filter(|task| match &params.session_id {
                Some(id) => task.session_id == *id,
                None => true,
            })
            .collect();
        let processing: Vec<_> = queue
            .processing
            .values()
            .filter(|task| match &params.session_id {
                Some(id) => task.session_id == *id,
                None => true,
            })
            .collect();
        let completed: Vec<_> = queue
            .completed
            .iter()
            .rev() // Show newest first
            .take(20) // Limit completed tasks
            .filter(|task| match &params.session_id {
                Some(id) => task.session_id == *id,
                None => true,
            })
            .collect();

        let response = json!({
            "pending": pending,
            "processing": processing,
            "completed": completed,
            "summary": {
                "pending_count": pending.len(),
                "processing_count": processing.len(),
                "completed_count": completed.len()
            }
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }

    /// Force cleanup of expired data
    ///
    /// Manually triggers cleanup of expired sessions and old completed tasks.
    /// Also updates server statistics.
    #[rmcp::tool(description = "Force cleanup of expired sessions and old tasks")]
    pub async fn cleanup_expired(&self) -> Result<CallToolResult, ErrorData> {
        let sessions_before = self.sessions.lock().await.len();

        self.cleanup().await;

        let sessions_after = self.sessions.lock().await.len();
        let cleaned_sessions = sessions_before.saturating_sub(sessions_after);

        let response = json!({
            "cleaned_sessions": cleaned_sessions,
            "active_sessions": sessions_after,
            "message": if cleaned_sessions > 0 {
                format!("Cleaned up {} expired sessions", cleaned_sessions)
            } else {
                "No expired sessions found".to_string()
            }
        });

        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            serde_json::to_string_pretty(&response).unwrap(),
        )]))
    }
}
