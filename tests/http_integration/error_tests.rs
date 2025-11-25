//! Error handling integration tests for HTTP transport.
//!
//! Tests error handling and edge cases over HTTP/SSE transport.

use crate::common::*;
use crate::http_json_args;
use rmcp::model::{CallToolRequestParam, GetPromptRequestParam, ReadResourceRequestParam};
use tokio::time::timeout;

#[tokio::test]
async fn test_calculator_divide_by_zero_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3120)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "divide",
                "a": 10,
                "b": 0
            ),
        }),
    )
    .await
    .expect("Tool call timed out")
    .expect("Calculator divide by zero should not panic");

    // The tool should return an error result, not panic
    assert!(
        result.is_error.unwrap_or(false),
        "Expected is_error to be true for divide by zero"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.to_lowercase().contains("zero")
            || text.to_lowercase().contains("error")
            || text.to_lowercase().contains("cannot"),
        "Expected error message about division by zero, got: {}",
        text
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_invalid_operation_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3121)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!(
                "operation": "invalid_op",
                "a": 10,
                "b": 5
            ),
        }),
    )
    .await
    .expect("Tool call timed out");

    // The rmcp SDK returns an McpError for unknown enum variants (deserialization failure)
    // rather than a tool result with is_error=true, so we expect an error here
    assert!(
        result.is_err(),
        "Expected error for invalid operation due to enum deserialization"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_call_nonexistent_tool_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3122)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "nonexistent_tool".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Tool call timed out");

    // Calling a nonexistent tool should return an error
    assert!(
        result.is_err(),
        "Expected error when calling nonexistent tool"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_echo_missing_required_parameter_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3123)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: None, // Missing required 'message' parameter
        }),
    )
    .await
    .expect("Tool call timed out");

    // Missing required parameter should return an error
    assert!(
        result.is_err(),
        "Expected error when missing required parameter"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_calculator_missing_parameters_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3124)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: http_json_args!("operation": "add"), // Missing a and b
        }),
    )
    .await
    .expect("Tool call timed out");

    // Missing required parameters should return an error
    assert!(
        result.is_err(),
        "Expected error when missing calculator parameters"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_read_nonexistent_resource_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3125)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.read_resource(ReadResourceRequestParam {
            uri: "nonexistent://resource".to_string(),
        }),
    )
    .await
    .expect("Resource read timed out");

    // Reading nonexistent resource should return an error
    assert!(
        result.is_err(),
        "Expected error when reading nonexistent resource"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_get_nonexistent_prompt_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3126)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(GetPromptRequestParam {
            name: "nonexistent_prompt".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Prompt get timed out");

    // Getting nonexistent prompt should return an error
    assert!(
        result.is_err(),
        "Expected error when getting nonexistent prompt"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_prompt_missing_required_arguments_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3127)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(GetPromptRequestParam {
            name: "code_review".into(),
            arguments: None, // Missing required 'language' and 'code' arguments
        }),
    )
    .await
    .expect("Prompt get timed out");

    // Missing required arguments should return an error
    assert!(
        result.is_err(),
        "Expected error when missing prompt arguments"
    );

    client.cancel().await.ok();
}

#[tokio::test]
async fn test_prompt_partial_arguments_http() {
    let (_server, client) = spawn_http_server_and_client_on_port(3128)
        .await
        .expect("Failed to spawn server");

    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(GetPromptRequestParam {
            name: "code_review".into(),
            arguments: prompt_args(&[("language", "rust")]), // Missing 'code' argument
        }),
    )
    .await
    .expect("Prompt get timed out");

    // Partial arguments should return an error
    assert!(
        result.is_err(),
        "Expected error when providing partial prompt arguments"
    );

    client.cancel().await.ok();
}
