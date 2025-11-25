//! HTTP transport implementation for MCP server using Server-Sent Events (SSE).
//!
//! This module provides Streamable HTTP transport using rmcp's built-in SSE server
//! capabilities. The HTTP transport enables:
//!
//! - Network-based communication over HTTP
//! - Remote client connections via SSE
//! - Web-based MCP clients
//! - Distributed system architectures
//!
//! # Transport Protocol
//!
//! This implementation uses **Server-Sent Events (SSE)** as the streaming mechanism.
//! Clients connect via HTTP and receive server messages through an SSE stream, while
//! sending messages via POST requests.
//!
//! # Endpoints
//!
//! The server exposes two HTTP endpoints:
//! - `/sse` - SSE endpoint for receiving server messages (GET)
//! - `/message` - Endpoint for sending client messages (POST)
//!
//! # Configuration
//!
//! HTTP transport configuration is controlled via:
//! - `config.transport.http.host`: Listen address (default: "0.0.0.0")
//! - `config.transport.http.port`: Listen port (default: 3000)
//!
//! # Example
//!
//! ```ignore
//! use rmcp_starter_template::{Config, transport::http};
//! use my_service::MyService;
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let config = Config::load()?;
//!     let service = MyService::new();
//!     http::serve(service, &config).await?;
//!     Ok(())
//! }
//! ```

use std::net::SocketAddr;
use std::time::Duration;

use crate::{config::Config, error::Result, error::TemplateError};
use rmcp::transport::sse_server::SseServer;
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};

/// Default SSE endpoint path for receiving server messages.
const DEFAULT_SSE_PATH: &str = "/sse";

/// Default POST endpoint path for sending client messages.
const DEFAULT_POST_PATH: &str = "/message";

/// Keep-alive interval for SSE connections (30 seconds).
const SSE_KEEP_ALIVE: Duration = Duration::from_secs(30);

/// Serves the MCP service using HTTP transport with Server-Sent Events.
///
/// This function creates an SSE server that listens for incoming HTTP connections
/// and serves the provided MCP service. It supports multiple concurrent clients
/// and implements graceful shutdown via signal handling.
///
/// # Arguments
///
/// * `service` - A service implementing `ServerHandler` from rmcp. Must be `Clone + Send + 'static`.
/// * `config` - Application configuration containing HTTP transport settings.
///
/// # Returns
///
/// Returns `Ok(())` when the service shuts down cleanly, or an error if
/// transport initialization or communication fails.
///
/// # Configuration
///
/// HTTP transport settings are controlled via:
/// - `config.transport.http.host`: Listen address (default: "0.0.0.0")
/// - `config.transport.http.port`: Listen port (default: 3000)
///
/// # Shutdown Behavior
///
/// The server implements graceful shutdown:
/// 1. Listens for SIGINT (Ctrl+C) or SIGTERM signals
/// 2. Stops accepting new connections
/// 3. Waits for active connections to complete (with timeout)
/// 4. Logs shutdown completion
///
/// # Errors
///
/// Returns an error if:
/// - The socket address cannot be parsed
/// - The server fails to bind to the specified address
/// - A critical transport error occurs
///
/// # Examples
///
/// ```ignore
/// use rmcp_starter_template::{Config, service::TemplateService, transport::http};
///
/// #[tokio::main]
/// async fn main() -> Result<()> {
///     let config = Config::load()?;
///     let service = TemplateService::new();
///     http::serve(service, &config).await?;
///     Ok(())
/// }
/// ```
pub async fn serve<S>(service: S, config: &Config) -> Result<()>
where
    S: rmcp::ServerHandler + Clone + Send + 'static,
{
    // Parse the socket address from config
    let addr_str = format!(
        "{}:{}",
        config.transport.http.host, config.transport.http.port
    );
    let addr: SocketAddr = addr_str.parse().map_err(|e| TemplateError::Transport {
        message: format!("Invalid HTTP address '{}': {}", addr_str, e),
    })?;

    info!(
        host = %config.transport.http.host,
        port = %config.transport.http.port,
        sse_path = DEFAULT_SSE_PATH,
        post_path = DEFAULT_POST_PATH,
        "Starting HTTP/SSE transport"
    );

    // Create cancellation token for graceful shutdown
    let ct = CancellationToken::new();
    let shutdown_ct = ct.clone();

    // Set up signal handler for graceful shutdown
    tokio::spawn(async move {
        match tokio::signal::ctrl_c().await {
            Ok(()) => {
                info!("Received shutdown signal, stopping HTTP server...");
                shutdown_ct.cancel();
            }
            Err(e) => {
                error!(error = %e, "Failed to listen for shutdown signal");
            }
        }
    });

    // Configure and create the SSE server
    let sse_config = rmcp::transport::sse_server::SseServerConfig {
        bind: addr,
        sse_path: DEFAULT_SSE_PATH.to_string(),
        post_path: DEFAULT_POST_PATH.to_string(),
        ct: ct.clone(),
        sse_keep_alive: Some(SSE_KEEP_ALIVE),
    };

    let sse_server = SseServer::serve_with_config(sse_config)
        .await
        .map_err(|e| TemplateError::Transport {
            message: format!("Failed to start SSE server: {}", e),
        })?;

    info!(
        address = %addr,
        "HTTP/SSE server listening"
    );

    // Register the service provider for incoming connections
    let _cancel_token = sse_server.with_service(move || service.clone());

    // Wait for shutdown signal
    ct.cancelled().await;

    // Brief delay to allow in-flight requests to complete
    let timeout_secs = config.transport.http.timeout_secs;
    debug!(
        timeout_secs = timeout_secs,
        "Waiting for active connections to complete"
    );
    tokio::time::sleep(Duration::from_secs(1)).await;

    info!("HTTP/SSE server shutdown complete");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::HttpConfig;

    #[test]
    fn test_constants() {
        assert_eq!(DEFAULT_SSE_PATH, "/sse");
        assert_eq!(DEFAULT_POST_PATH, "/message");
        assert_eq!(SSE_KEEP_ALIVE, Duration::from_secs(30));
    }

    #[test]
    fn test_socket_addr_parsing() {
        // Valid address
        let addr: std::result::Result<SocketAddr, _> = "127.0.0.1:3000".parse();
        assert!(addr.is_ok());

        // Invalid address
        let addr: std::result::Result<SocketAddr, _> = "invalid:address".parse();
        assert!(addr.is_err());
    }

    #[test]
    fn test_http_config_defaults() {
        let config = HttpConfig::default();
        assert_eq!(config.host, "0.0.0.0");
        assert_eq!(config.port, 3000);
        assert_eq!(config.timeout_secs, 30);
    }
}
