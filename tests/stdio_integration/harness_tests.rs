//! Test harness setup tests - Server connection and capability verification.
//!
//! Step 7.2.1.1: Set up test harness for stdio transport

use crate::common::{TEST_TIMEOUT, TOOL_TIMEOUT, spawn_test_server, spawn_test_server_or_panic};
use tokio::time::timeout;

#[tokio::test]
async fn test_server_starts_and_responds_to_initialize() {
    let result = timeout(TEST_TIMEOUT, spawn_test_server()).await;

    assert!(result.is_ok(), "Test timed out");
    let client_result = result.unwrap();
    assert!(
        client_result.is_ok(),
        "Failed to spawn server: {:?}",
        client_result.err()
    );

    let client = client_result.unwrap();

    // Verify the server returns valid peer info
    let peer_info = client.peer_info();
    assert!(peer_info.is_some(), "Server did not return peer info");

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_server_capabilities_include_tools() {
    let client = spawn_test_server_or_panic().await;

    let peer_info = client.peer_info().expect("No peer info");
    let capabilities = &peer_info.capabilities;

    // Server should have tools capability
    assert!(capabilities.tools.is_some(), "Server should support tools");

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_server_capabilities_include_resources() {
    let client = spawn_test_server_or_panic().await;

    let peer_info = client.peer_info().expect("No peer info");
    let capabilities = &peer_info.capabilities;

    // Server should have resources capability
    assert!(
        capabilities.resources.is_some(),
        "Server should support resources"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_server_capabilities_include_prompts() {
    let client = spawn_test_server_or_panic().await;

    let peer_info = client.peer_info().expect("No peer info");
    let capabilities = &peer_info.capabilities;

    // Server should have prompts capability
    assert!(
        capabilities.prompts.is_some(),
        "Server should support prompts"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_list_tools_returns_expected_tools() {
    let client = spawn_test_server_or_panic().await;

    // Get all tools
    let tools_result = timeout(TOOL_TIMEOUT, client.list_all_tools()).await;
    assert!(tools_result.is_ok(), "Timed out listing tools");
    let tools = tools_result.unwrap().expect("Failed to list tools");

    // Extract tool names
    let tool_names: Vec<&str> = tools.iter().map(|t| &*t.name).collect();

    // Verify expected tools are present
    assert!(
        tool_names.contains(&"echo"),
        "echo tool not found. Found: {:?}",
        tool_names
    );
    assert!(
        tool_names.contains(&"calculate"),
        "calculate tool not found. Found: {:?}",
        tool_names
    );
    assert!(
        tool_names.contains(&"get_counter"),
        "get_counter tool not found. Found: {:?}",
        tool_names
    );
    assert!(
        tool_names.contains(&"increment_counter"),
        "increment_counter tool not found. Found: {:?}",
        tool_names
    );
    assert!(
        tool_names.contains(&"reset_counter"),
        "reset_counter tool not found. Found: {:?}",
        tool_names
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_server_returns_valid_server_info() {
    let client = spawn_test_server_or_panic().await;

    let peer_info = client.peer_info().expect("No peer info");

    // Server info should have instructions
    assert!(
        peer_info.instructions.is_some(),
        "Server should provide instructions"
    );

    // Clean up
    let _ = client.cancel().await;
}
