//! Common test utilities for stdio integration tests.
//!
//! This module provides shared functionality for spawning the MCP server
//! and interacting with it via the rmcp client.

use rmcp::{
    ServiceExt,
    transport::{ConfigureCommandExt, TokioChildProcess},
};
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

/// Default timeout for test operations.
pub const TEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Short timeout for individual tool calls.
pub const TOOL_TIMEOUT: Duration = Duration::from_secs(10);

/// Type alias for the MCP client connected to the test server.
/// The `()` represents the default client handler (no-op handler).
pub type TestClient = rmcp::service::RunningService<rmcp::RoleClient, ()>;

/// Spawns the MCP server and returns a connected client.
///
/// This function:
/// 1. Spawns the `mcp-server` binary with stdio transport
/// 2. Connects an rmcp client to it
/// 3. Returns the client ready for testing
///
/// # Errors
///
/// Returns an error if the server fails to spawn or the client fails to connect.
pub async fn spawn_test_server() -> Result<TestClient, Box<dyn std::error::Error + Send + Sync>> {
    // Get the path to the binary - it should be in target/debug when running tests
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let binary_path = format!("{}/target/debug/mcp-server", manifest_dir);

    // Spawn the server directly from the built binary
    // Note: The binary should already be built as part of the test compilation
    let transport = TokioChildProcess::new(Command::new(&binary_path).configure(|cmd| {
        cmd.arg("serve").arg("--transport").arg("stdio");
    }))?;

    // Create client and connect to server
    let client = ().serve(transport).await?;

    Ok(client)
}

/// Spawns a test server with timeout, panicking on failure.
pub async fn spawn_test_server_or_panic() -> TestClient {
    timeout(TEST_TIMEOUT, spawn_test_server())
        .await
        .expect("Test timed out during server spawn")
        .expect("Failed to spawn server")
}

/// Helper macro to create a JSON object for tool arguments.
///
/// Converts to `Option<Map<String, Value>>` as expected by `CallToolRequestParam`.
#[macro_export]
macro_rules! json_args {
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
