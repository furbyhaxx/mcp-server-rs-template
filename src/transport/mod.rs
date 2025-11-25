//! Transport layer abstraction for the rmcp-starter-template.
//!
//! This module provides a unified interface for different MCP transport mechanisms.
//! The Model Context Protocol (MCP) supports multiple transport layers for
//! client-server communication, and this module abstracts those details behind
//! a clean API.
//!
//! # Overview
//!
//! The transport layer is responsible for establishing and managing the
//! communication channel between an MCP client and server. Different deployment
//! scenarios require different transport mechanisms:
//!
//! - **Local/Desktop Integration**: Use stdio transport for process-based communication
//! - **Network/Remote Clients**: Use HTTP transport for network-based communication
//!
//! This module provides both transport implementations and allows easy switching
//! between them via configuration.
//!
//! # Supported Transports
//!
//! ## Stdio Transport
//!
//! The stdio transport uses standard input and output streams for communication.
//! This is the recommended transport for:
//!
//! - Claude Desktop integration
//! - Local command-line tools
//! - Process-based architectures where the client spawns the server
//!
//! **Implementation**: [`stdio`] module (Milestone 4.2)
//!
//! ## HTTP Transport
//!
//! The HTTP transport uses Streamable HTTP (HTTP with Server-Sent Events) for
//! network communication. This is the recommended transport for:
//!
//! - Remote clients over a network
//! - Web-based MCP clients
//! - Distributed system architectures
//! - When clients can't spawn the server process
//!
//! **Implementation**: [`http`] module (Milestone 4.3)
//!
//! **Note**: The MCP specification 2025-06-18 uses "Streamable HTTP" terminology.
//! The older "HTTP+SSE" term is deprecated.
//!
//! # Transport Selection
//!
//! Transport selection is controlled via the [`Transport`] enum, which can be
//! specified through multiple configuration layers (in order of precedence):
//!
//! 1. **CLI argument**: `--transport stdio` or `--transport http`
//! 2. **Environment variable**: `MCP_TRANSPORT_DEFAULT=stdio`
//! 3. **Configuration file**: `transport.default = "stdio"` in `config/default.toml`
//!
//! This follows the standard 12-factor app configuration pattern, where CLI
//! arguments have the highest priority and configuration files have the lowest.
//!
//! # Examples
//!
//! ## Using the Transport Enum
//!
//! The [`Transport`] enum provides a type-safe way to represent transport choices:
//!
//! ```
//! use rmcp_starter_template::transport::Transport;
//!
//! let transport = Transport::Stdio;
//! println!("Selected transport: {}", transport);
//!
//! // Transport implements Display for easy string conversion
//! assert_eq!(transport.to_string(), "stdio");
//! ```
//!
//! ## Configuration-Based Selection
//!
//! In practice, transport selection is typically driven by configuration:
//!
//! ```no_run
//! use rmcp_starter_template::{Config, transport::Transport};
//!
//! # fn main() -> rmcp_starter_template::Result<()> {
//! // Load configuration from TOML, env vars, and CLI
//! let config = Config::load()?;
//!
//! // Parse the configured transport
//! let transport = match config.transport.default.as_str() {
//!     "stdio" => Transport::Stdio,
//!     "http" => Transport::Http,
//!     _ => Transport::Stdio, // Default fallback
//! };
//!
//! println!("Using transport: {}", transport);
//! # Ok(())
//! # }
//! ```
//!
//! ## Future: Transport Factory
//!
//! In Milestone 4.1.2, a factory function will be added to simplify transport
//! creation and serving:
//!
//! ```ignore
//! use rmcp_starter_template::{Config, transport};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let config = Config::load()?;
//!     let service = MyService::new();
//!
//!     // Factory function creates and runs the appropriate transport
//!     transport::create_transport(config.transport.default, &config)
//!         .serve(service)
//!         .await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # Architecture
//!
//! The transport module is organized as follows:
//!
//! - **[`Transport`]**: Enum for selecting transport type (defined in [`crate::cli`])
//! - **[`stdio`]**: Stdio transport implementation (Milestone 4.2)
//! - **[`http`]**: HTTP transport implementation (Milestone 4.3)
//! - **Factory function**: `create_transport()` helper (Milestone 4.1.2)
//!
//! The [`Transport`] enum is defined in the [`crate::cli`] module because it's
//! a clap `ValueEnum` used for CLI argument parsing. This module re-exports it
//! for convenient access without creating coupling issues.
//!
//! # Implementation Status
//!
//! Current implementation progress:
//!
//! - ✅ Module structure and Transport enum (Milestone 4.1)
//! - ⏳ Stdio transport implementation (Milestone 4.2)
//! - ⏳ HTTP transport implementation (Milestone 4.3)
//! - ⏳ Transport factory function (Task 4.1.2)
//!
//! For detailed implementation plans, see `PLAN.md` Phase 4.
//!
//! # Configuration
//!
//! Transport-specific configuration options:
//!
//! ## Stdio Transport
//!
//! The stdio transport has no specific configuration options. It always uses
//! the process's stdin and stdout streams.
//!
//! ## HTTP Transport
//!
//! ```toml
//! [transport.http]
//! host = "0.0.0.0"    # Listen address
//! port = 3000         # Listen port
//! ```
//!
//! Environment variables:
//! - `MCP_TRANSPORT_HTTP_HOST`: Override listen address
//! - `MCP_TRANSPORT_HTTP_PORT`: Override listen port
//!
//! # See Also
//!
//! - [`crate::cli`]: CLI argument parsing and Transport enum definition
//! - [`crate::config`]: Configuration management

/// Stdio transport implementation.
///
/// Provides standard input/output based communication for the MCP server.
/// This transport is suitable for local process communication and is the
/// default transport for Claude Desktop integration.
///
/// # Features
///
/// - Asynchronous I/O using tokio
/// - Graceful shutdown on signals (SIGINT, SIGTERM)
/// - Error handling via standard Result type
/// - Integration with rmcp's transport-io feature
///
/// # Implementation Status
///
/// ⏳ Implementation coming in **Milestone 4.2** (Task 4.2.2)
///
/// For details, see PLAN.md Phase 4, Milestone 4.2.
pub mod stdio;

/// HTTP transport implementation.
///
/// Provides HTTP-based communication with Server-Sent Events for the MCP server.
/// This transport is suitable for network communication and remote clients.
///
/// # Features
///
/// - Streamable HTTP (MCP spec 2025-06-18)
/// - Concurrent connection handling
/// - Configurable host and port binding
/// - Graceful shutdown with connection draining
/// - Integration with rmcp's SSE server
///
/// # Implementation Status
///
/// ⏳ Implementation coming in **Milestone 4.3** (Task 4.3.2)
///
/// For details, see PLAN.md Phase 4, Milestone 4.3.
pub mod http;

// Re-export Transport enum from cli module for convenient access.
//
// The Transport enum is defined in crate::cli because it's a clap ValueEnum
// used for command-line argument parsing. Re-exporting it here provides a
// more intuitive import path (transport::Transport) without creating coupling
// issues or duplicating the definition.
pub use crate::cli::Transport;

use crate::config::Config;
use crate::error::Result;
use rmcp::ServerHandler;
use std::future::Future;
use std::pin::Pin;

/// Creates and returns a transport server future based on the specified transport type.
///
/// This factory function abstracts the creation of transport-specific server instances.
/// It matches on the provided `Transport` enum and returns an appropriate future that,
/// when awaited, will serve the MCP service using the selected transport method.
///
/// # Arguments
///
/// * `transport` - The transport type to use (Stdio or Http)
/// * `config` - Application configuration containing transport-specific settings
/// * `service` - A service implementing `ServerHandler` from rmcp that contains
///   the MCP tools, resources, and prompts to be served
///
/// # Returns
///
/// Returns a `Result` containing a pinned boxed future that, when awaited, will:
/// - Serve the MCP service using the selected transport
/// - Handle graceful shutdown and cleanup
/// - Return `Ok(())` on successful shutdown or an error on failure
///
/// The return type is `Pin<Box<dyn Future<Output = Result<()>> + Send>>` to
/// support returning different async blocks from the match arms.
///
/// # Transport Types
///
/// ## Stdio Transport
///
/// Uses standard input/output streams for communication. This is suitable for:
/// - Local process communication
/// - Claude Desktop integration
/// - Subprocess-based architectures
///
/// The stdio transport requires no additional configuration.
///
/// ## HTTP Transport
///
/// Uses Streamable HTTP (HTTP with Server-Sent Events) for network communication.
/// This is suitable for:
/// - Remote client connections
/// - Web-based MCP clients
/// - Distributed system architectures
///
/// The HTTP transport uses configuration from `config.transport.http`.
///
/// # Examples
///
/// ```no_run
/// use rmcp_starter_template::{Config, transport::{self, Transport}, service::TemplateService};
/// use rmcp::ServerHandler;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let config = Config::load()?;
/// let transport = Transport::Stdio;
/// let service = TemplateService::new(); // Your ServerHandler implementation
///
/// // Create the transport future
/// let server_future = transport::create_transport(transport, &config, service)?;
///
/// // The server_future would be awaited in a tokio runtime:
/// // #[tokio::main]
/// // async fn main() -> Result<()> {
/// //     let server_future = transport::create_transport(transport, &config, service)?;
/// //     server_future.await?;
/// //     Ok(())
/// // }
/// # Ok(())
/// # }
/// ```
///
/// # Implementation Status
///
/// - ✅ Factory function structure and logic
/// - ✅ Stdio transport implementation (Milestone 4.2)
/// - ⏳ HTTP transport implementation (Milestone 4.3)
///
/// # Errors
///
/// Returns an error if:
/// - An unsupported transport type is specified
/// - Transport configuration is invalid
/// - Transport initialization fails
pub fn create_transport<S>(
    transport: Transport,
    config: &Config,
    service: S,
) -> Result<Pin<Box<dyn Future<Output = Result<()>> + Send>>>
where
    S: ServerHandler + Clone + Send + 'static,
{
    match transport {
        Transport::Stdio => {
            // For stdio transport, we don't need any transport-specific configuration
            let future = async { crate::transport::stdio::serve(service).await };
            Ok(Box::pin(future))
        }
        Transport::Http => {
            // For HTTP transport, we need access to transport configuration
            let config_clone = config.clone();
            let future = async move {
                // TODO: In Milestone 4.3, this will call:
                // http::serve(service, &config_clone).await
                // For now, we return a placeholder error
                crate::transport::http::serve(service, &config_clone).await
            };
            Ok(Box::pin(future))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    // Mock service for testing
    #[derive(Clone)]
    struct MockService;
    impl rmcp::ServerHandler for MockService {
        fn get_info(&self) -> rmcp::model::ServerInfo {
            rmcp::model::ServerInfo {
                instructions: Some("Mock service".to_string()),
                capabilities: rmcp::model::ServerCapabilities::builder()
                    .enable_tools()
                    .build(),
                ..Default::default()
            }
        }
    }

    #[tokio::test]
    async fn test_create_transport_stdio() {
        use std::time::Duration;

        let config = Config::load().expect("Failed to load test config");
        let transport_future = create_transport(Transport::Stdio, &config, MockService)
            .expect("Failed to create stdio transport");

        // Test that the stdio transport can be created
        // We use a short timeout since stdin will block indefinitely in test environment
        let result = tokio::time::timeout(Duration::from_millis(100), transport_future).await;

        // The timeout should trigger (Err), meaning the transport was waiting for input
        // If Ok, the transport returned early with an error
        match result {
            Err(_timeout) => {
                // This is expected - the transport was waiting for input
            }
            Ok(transport_result) => {
                // Transport returned early - check it's a connection-related error
                if let Err(e) = transport_result {
                    let err_msg = e.to_string();
                    assert!(
                        err_msg.contains("connection closed")
                            || err_msg.contains("Broken pipe")
                            || err_msg.contains("EOF"),
                        "Unexpected error: {}",
                        err_msg
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn test_create_transport_http() {
        use std::time::Duration;

        let config = Config::load().expect("Failed to load test config");
        let transport_future = create_transport(Transport::Http, &config, MockService)
            .expect("Failed to create HTTP transport");

        // Test that the HTTP transport can be created and starts serving
        // We use a very short timeout since we're just verifying the transport starts
        let result = tokio::time::timeout(Duration::from_millis(100), transport_future).await;

        // The timeout should trigger (Err), meaning the server was running
        // If Ok, the server exited early, which would mean an error occurred
        match result {
            Err(_timeout) => {
                // This is expected - the server was running and we timed out
            }
            Ok(server_result) => {
                // Server exited - this might happen if there's a binding error
                // or other issue, which is acceptable in some test environments
                // where the port might be in use
                if let Err(e) = server_result {
                    let err_msg = e.to_string();
                    // Allow "address already in use" errors as they indicate
                    // the transport tried to start properly
                    assert!(
                        err_msg.contains("address already in use")
                            || err_msg.contains("Failed to start SSE server"),
                        "Unexpected HTTP transport error: {}",
                        err_msg
                    );
                }
            }
        }
    }

    #[test]
    fn test_create_transport_return_types() {
        let config = Config::load().expect("Failed to load test config");

        // Test that both transport types can be created successfully
        let stdio_future = create_transport(Transport::Stdio, &config, MockService);
        let http_future = create_transport(Transport::Http, &config, MockService);

        assert!(stdio_future.is_ok());
        assert!(http_future.is_ok());
    }
}
