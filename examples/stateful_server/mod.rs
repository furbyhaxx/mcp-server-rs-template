//! Stateful MCP Server Example
//!
//! This example demonstrates advanced shared state management patterns for MCP servers,
//! focusing on real-world scenarios where multiple tools need to access and modify
//! shared data concurrently and safely.
//!
//! ## Key Concepts Demonstrated
//!
//! 1. **User Session Management**: Track active user sessions with unique IDs and timestamps
//! 2. **Task Queue Processing**: Implement a concurrent work queue with status tracking
//! 3. **Global Statistics**: Maintain usage metrics across all operations
//! 4. **Concurrent Access Patterns**: Safe shared state access using Arc<tokio::sync::Mutex<T>>
//! 5. **Resource Cleanup**: Automatic cleanup of expired sessions and completed tasks
//!
//! ## Architecture Overview
//!
//! The `StatefulService` struct contains multiple Arc<Mutex<T>> fields, each managing
//! a different aspect of shared state:
//!
//! - `sessions`: User session data with automatic expiration
//! - `task_queue`: Pending and processing tasks with status tracking
//! - `statistics`: Global usage metrics and performance counters
//!
//! ## Shared State Patterns
//!
//! ### Pattern 1: Session Management
//! ```rust
//! // Each session gets a unique ID and timestamp
//! // Sessions automatically expire after inactivity
//! let mut sessions = self.sessions.lock().await;
//! sessions.insert(session_id.clone(), session_data);
//! ```
//!
//! ### Pattern 2: Task Queue with Status
//! ```rust
//! // Tasks progress through states: pending -> processing -> completed/failed
//! let mut queue = self.task_queue.lock().await;
//! let task = queue.pending.remove(task_index);
//! queue.processing.insert(task_id.clone(), task);
//! ```
//!
//! ### Pattern 3: Statistics Tracking
//! ```rust
//! // Global counters updated atomically from multiple tools
//! let mut stats = self.statistics.lock().await;
//! stats.total_operations += 1;
//! stats.active_sessions = sessions.len();
//! ```
//!
//! ## Concurrency Safety
//!
//! All shared state uses `Arc<tokio::sync::Mutex<T>>` which provides:
//! - Thread-safe access across concurrent tool calls
//! - Async-friendly locking that doesn't block the runtime
//! - Automatic deadlock prevention
//!
//! ## Usage
//!
//! Run this example with:
//! ```bash
//! cargo run --example stateful_server
//! ```
//!
//! The server will start and listen for MCP commands via stdio.

pub mod models;
pub mod params;
pub mod service;

use rmcp::ServiceExt;

pub use models::*;
pub use params::*;
pub use service::StatefulService;

/// Main entry point for the stateful server example
#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create the stateful service
    let service = StatefulService::new();

    println!("🚀 Stateful MCP Server Example");
    println!("Demonstrating advanced shared state patterns:");
    println!("  • User session management");
    println!("  • Task queue processing");
    println!("  • Global statistics tracking");
    println!("  • Concurrent access safety");
    println!();
    println!("Available tools:");
    println!("  • create_session - Create new user session");
    println!("  • update_session - Update existing session");
    println!("  • queue_task - Add task to processing queue");
    println!("  • process_tasks - Process pending tasks");
    println!("  • get_session - Get session information");
    println!("  • get_task_status - Get task status");
    println!("  • get_statistics - Get server statistics");
    println!("  • list_sessions - List all active sessions");
    println!("  • list_tasks - List tasks by status");
    println!("  • cleanup_expired - Force cleanup expired data");
    println!();
    println!("Server starting on stdio transport...");

    // Start the MCP server with stdio transport
    let (stdin, stdout) = (tokio::io::stdin(), tokio::io::stdout());
    let service = service.serve((stdin, stdout)).await?;
    service.waiting().await?;

    Ok(())
}
