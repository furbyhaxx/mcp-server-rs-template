//! Stdio transport implementation for MCP server.
//!
//! This module provides stdio-based transport using rmcp's transport-io feature.
//! The stdio transport enables communication via standard input and output streams,
//! making it suitable for:
//!
//! - Local process communication
//! - Claude Desktop integration
//! - Command-line MCP client tools
//! - Subprocess-based architectures
//!
//! # Features
//!
//! - Asynchronous I/O using rmcp's transport-io feature
//! - Full MCP protocol support via rmcp library
//! - Error handling with comprehensive error messages
//! - Integration with tokio async runtime
//!
//! # Implementation Status
//!
//! ✅ **Implemented**: Complete stdio transport functionality (Milestone 4.2)
//!
//! For details, see PLAN.md Phase 4, Milestone 4.2.

use crate::{error::Result, error::TemplateError};
use rmcp::{ServerHandler, ServiceExt};
use tokio::io::{stdin, stdout};

/// Serves the MCP service using stdio transport.
///
/// This function provides standard input/output based communication for the MCP server
/// using tokio's stdin/stdout streams. It handles the complete MCP protocol communication
/// via stdin/stdout streams, making it suitable for local process communication and
/// Claude Desktop integration.
///
/// The function follows rmcp's two-phase service startup pattern:
/// 1. Initialize the service with the stdio transport
/// 2. Wait for and handle MCP protocol communication
///
/// # Arguments
///
/// * `service` - A service implementing `ServerHandler` from rmcp that contains
///   the MCP tools, resources, and prompts to be served
///
/// # Returns
///
/// Returns `Ok(())` when the service shuts down cleanly, or an error if
/// transport initialization or communication fails.
///
/// # Errors
///
/// Returns `TemplateError::Transport` if:
/// - Service initialization fails
/// - Stdio transport creation fails
/// - MCP protocol communication encounters errors
/// - The waiting phase is interrupted or fails
///
/// # Examples
///
/// ```ignore
/// use rmcp_starter_template::transport::stdio;
/// use my_service::MyService;
///
/// #[tokio::main]
/// async fn main() -> Result<()> {
///     let service = MyService::new();
///     stdio::serve(service).await?;
///     Ok(())
/// }
/// ```
pub async fn serve(service: impl ServerHandler) -> Result<()> {
    // Create the stdio transport using tokio's stdin/stdout
    let transport = (stdin(), stdout());

    // Initialize the service with the transport
    let service = service
        .serve(transport)
        .await
        .map_err(|e| TemplateError::Transport {
            message: format!("Failed to initialize stdio transport service: {}", e),
        })?;

    // Wait for and handle MCP communication
    service
        .waiting()
        .await
        .map_err(|e| TemplateError::Transport {
            message: format!("Failed while waiting for stdio MCP communication: {}", e),
        })?;

    Ok(())
}
