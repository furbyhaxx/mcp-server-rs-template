//! Common test utilities for HTTP integration tests.
//!
//! This module provides shared functionality for spawning the MCP server
//! with HTTP transport and interacting with it via the rmcp SSE client.

use rmcp::{ServiceExt, transport::sse_client::SseClientTransport};
use std::net::TcpStream;
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::time::sleep;

/// Short timeout for individual tool calls.
pub const TOOL_TIMEOUT: Duration = Duration::from_secs(10);

/// Timeout for server startup.
pub const SERVER_STARTUP_TIMEOUT: Duration = Duration::from_secs(15);

/// Type alias for the MCP client connected to the HTTP test server.
pub type HttpTestClient = rmcp::service::RunningService<rmcp::RoleClient, ()>;

/// A test server handle that manages the server process lifecycle.
pub struct TestServer {
    process: Child,
    port: u16,
}

impl TestServer {
    /// Get the base URL for the server.
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Get the SSE endpoint URL.
    pub fn sse_url(&self) -> String {
        format!("{}/sse", self.base_url())
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        // Attempt to kill the server process on cleanup
        let _ = self.process.start_kill();
    }
}

/// Waits for the HTTP server to be ready by checking if the port is accepting connections.
async fn wait_for_server_ready(port: u16, timeout_duration: Duration) -> bool {
    let start = std::time::Instant::now();
    let addr = format!("127.0.0.1:{}", port);

    while start.elapsed() < timeout_duration {
        if TcpStream::connect(&addr).is_ok() {
            // Give the server a moment to fully initialize
            sleep(Duration::from_millis(100)).await;
            return true;
        }
        sleep(Duration::from_millis(100)).await;
    }
    false
}

/// Spawns the MCP server with HTTP transport on a specific port.
pub async fn spawn_http_server_and_client_on_port(
    port: u16,
) -> Result<(TestServer, HttpTestClient), Box<dyn std::error::Error + Send + Sync>> {
    // Get the path to the binary - it should be in target/debug when running tests
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let binary_path = format!("{}/target/debug/mcp-server", manifest_dir);

    // Spawn the server directly from the built binary
    // Note: The binary should already be built as part of the test compilation
    let process = Command::new(&binary_path)
        .arg("serve")
        .arg("--transport")
        .arg("http")
        .env("MCP_TRANSPORT_HTTP_PORT", port.to_string())
        .env("MCP_TRANSPORT_HTTP_HOST", "127.0.0.1")
        .stdout(std::process::Stdio::null()) // Suppress stdout to avoid interfering with tests
        .stderr(std::process::Stdio::null()) // Suppress stderr
        .kill_on_drop(true)
        .spawn()?;

    let server = TestServer { process, port };

    // Wait for the server to be ready
    if !wait_for_server_ready(port, SERVER_STARTUP_TIMEOUT).await {
        return Err(format!(
            "HTTP server failed to start within {:?}",
            SERVER_STARTUP_TIMEOUT
        )
        .into());
    }

    // Connect the SSE client
    let transport = SseClientTransport::start(server.sse_url()).await?;
    let client = ().serve(transport).await?;

    Ok((server, client))
}

/// Helper macro to create a JSON object for tool arguments.
///
/// Converts to `Option<Map<String, Value>>` as expected by `CallToolRequestParam`.
#[macro_export]
macro_rules! http_json_args {
    ($($key:literal : $value:expr),* $(,)?) => {{
        let map: serde_json::Map<String, serde_json::Value> = {
            let mut m = serde_json::Map::new();
            $(
                m.insert($key.to_string(), serde_json::json!($value));
            )*
            m
        };
        Some(map)
    }};
}

/// Extracts text content from a vector of Content objects.
pub fn extract_text_content(content: &[rmcp::model::Annotated<rmcp::model::RawContent>]) -> String {
    content
        .iter()
        .filter_map(|c| match &c.raw {
            rmcp::model::RawContent::Text(text) => Some(text.text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Helper to create arguments map for prompts.
pub fn prompt_args(args: &[(&str, &str)]) -> Option<serde_json::Map<String, serde_json::Value>> {
    let mut map = serde_json::Map::new();
    for (key, value) in args {
        map.insert(key.to_string(), serde_json::json!(value));
    }
    Some(map)
}
