//! Echo tool integration tests.
//!
//! Step 7.2.1.2: Test echo tool via stdio

use crate::common::{TOOL_TIMEOUT, extract_text_content, spawn_test_server_or_panic};
use crate::json_args;
use rmcp::model::CallToolRequestParam;
use tokio::time::timeout;

#[tokio::test]
async fn test_echo_tool_basic() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": "Hello, MCP!"),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call echo tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Echo tool returned error"
    );
    assert!(
        !result.content.is_empty(),
        "Echo tool returned empty content"
    );

    // Check the echoed message
    let text = extract_text_content(&result.content);
    assert!(
        text.contains("Hello, MCP!"),
        "Expected 'Hello, MCP!' in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_tool_empty_message() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool with empty message
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": ""),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call echo tool");

    // Should succeed even with empty message
    assert!(
        !result.is_error.unwrap_or(false),
        "Echo tool returned error for empty message"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_tool_special_characters() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool with special characters
    let special_message = "Hello! @#$%^&*() \"quotes\" 'apostrophes' \n\tnewline+tab";
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": special_message),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call echo tool");

    // Should handle special characters
    assert!(
        !result.is_error.unwrap_or(false),
        "Echo tool returned error for special characters"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("Hello!"),
        "Expected 'Hello!' in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_tool_unicode() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool with unicode
    let unicode_message = "こんにちは! 世界 🌍 émojis ñ ü";
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": unicode_message),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call echo tool");

    // Should handle unicode
    assert!(
        !result.is_error.unwrap_or(false),
        "Echo tool returned error for unicode"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("こんにちは"),
        "Expected Japanese characters in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_tool_long_message() {
    let client = spawn_test_server_or_panic().await;

    // Create a long message (1KB of text)
    let long_message = "A".repeat(1024);
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": long_message),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call echo tool");

    // Should handle long messages
    assert!(
        !result.is_error.unwrap_or(false),
        "Echo tool returned error for long message"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.len() > 1024,
        "Response should contain the long message"
    );

    // Clean up
    let _ = client.cancel().await;
}
