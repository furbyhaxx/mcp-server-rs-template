//! Echo tool integration tests for HTTP transport.
//!
//! Tests the echo tool functionality over HTTP/SSE transport.

use crate::common::*;
use crate::http_json_args;
use rmcp::model::CallToolRequestParam;
use tokio::time::timeout;

#[tokio::test]
async fn test_echo_tool_basic_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3100)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: http_json_args!("message": "Hello, HTTP!"),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Echo tool call failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("Hello, HTTP!"),
        "Expected echo response to contain 'Hello, HTTP!', got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_echo_tool_empty_message_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3101)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: http_json_args!("message": ""),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Echo tool call with empty message failed");

    // Even empty messages should be echoed
    let text = extract_text_content(&result.content);
    assert!(
        text.contains("Echo:"),
        "Expected echo response format, got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_echo_tool_special_characters_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3102)
        .await
        .expect("Failed to spawn server");

    let special_message = "Hello! @#$%^&*()_+-=[]{}|;':\",./<>?";

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: http_json_args!("message": special_message),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Echo tool call with special characters failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains(special_message),
        "Expected special characters to be preserved, got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_echo_tool_unicode_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3103)
        .await
        .expect("Failed to spawn server");

    let unicode_message = "Hello 世界! 🌍 Привет мир! مرحبا بالعالم";

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: http_json_args!("message": unicode_message),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Echo tool call with unicode failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains(unicode_message),
        "Expected unicode to be preserved, got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_echo_tool_long_message_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3104)
        .await
        .expect("Failed to spawn server");

    let long_message = "A".repeat(10000);

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: http_json_args!("message": long_message.clone()),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Echo tool call with long message failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains(&long_message),
        "Expected long message to be preserved, length: {}",
        text.len()
    );

    client.cancel().await.ok();
}
