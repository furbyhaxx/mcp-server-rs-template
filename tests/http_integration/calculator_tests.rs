//! Calculator and counter tool integration tests for HTTP transport.
//!
//! Tests the calculator and counter tools over HTTP/SSE transport.

use crate::common::*;
use crate::http_json_args;
use rmcp::model::CallToolRequestParam;
use tokio::time::timeout;

#[tokio::test]
async fn test_calculator_add_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3110)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "add",
                "a": 10,
                "b": 5
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator add failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("15"), "Expected 10 + 5 = 15, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_subtract_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3111)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "subtract",
                "a": 10,
                "b": 3
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator subtract failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("7"), "Expected 10 - 3 = 7, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_multiply_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3112)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "multiply",
                "a": 7,
                "b": 8
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator multiply failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("56"), "Expected 7 * 8 = 56, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_divide_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3113)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "divide",
                "a": 20,
                "b": 4
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator divide failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("5"), "Expected 20 / 4 = 5, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_floating_point_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3114)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "divide",
                "a": 7,
                "b": 2
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator floating point divide failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("3.5"), "Expected 7 / 2 = 3.5, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_negative_numbers_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3115)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "add",
                "a": -5,
                "b": 10
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator with negative numbers failed");

    let text = extract_text_content(&result.content);
    assert!(text.contains("5"), "Expected -5 + 10 = 5, got: {}", text);

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_counter_tools_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3116)
        .await
        .expect("Failed to spawn server");

    // Reset counter to ensure clean state
    let _ = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "reset_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Reset timed out")
    .expect("Reset counter failed");

    // Get initial counter value
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "get_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Get counter timed out")
    .expect("Get counter failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("0"),
        "Expected initial counter to be 0, got: {}",
        text
    );

    // Increment counter
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "increment_counter".into(),
            arguments: http_json_args!("amount": 5),
        }),
    )
    .await
    .expect("Increment timed out")
    .expect("Increment counter failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("5"),
        "Expected counter to be 5 after increment, got: {}",
        text
    );

    // Increment again
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "increment_counter".into(),
            arguments: http_json_args!("amount": 3),
        }),
    )
    .await
    .expect("Second increment timed out")
    .expect("Second increment failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("8"),
        "Expected counter to be 8 after second increment, got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_counter_increment_default_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3117)
        .await
        .expect("Failed to spawn server");

    // Reset counter first
    let _ = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "reset_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Reset timed out")
    .expect("Reset counter failed");

    // Increment with default amount (1)
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "increment_counter".into(),
            arguments: http_json_args!("amount": 1),
        }),
    )
    .await
    .expect("Increment timed out")
    .expect("Increment with default amount failed");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("1"),
        "Expected counter to be 1 after default increment, got: {}",
        text
    );

    client.cancel().await.ok();
}
