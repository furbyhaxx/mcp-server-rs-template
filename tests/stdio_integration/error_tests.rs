//! Error handling integration tests.
//!
//! Step 7.2.1.4: Test error handling via stdio

use crate::common::{TOOL_TIMEOUT, extract_text_content, prompt_args, spawn_test_server_or_panic};
use crate::json_args;
use rmcp::model::CallToolRequestParam;
use tokio::time::timeout;

#[tokio::test]
async fn test_calculator_divide_by_zero() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with division by zero
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 10.0,
                "b": 0.0,
                "operation": "divide"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Should return an error result (is_error = true)
    assert!(
        result.is_error.unwrap_or(false),
        "Division by zero should return error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.to_lowercase().contains("division by zero")
            || text.to_lowercase().contains("not allowed"),
        "Expected division by zero error message: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_call_nonexistent_tool() {
    let client = spawn_test_server_or_panic().await;

    // Call a tool that doesn't exist
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "nonexistent_tool_xyz123".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when calling nonexistent tool"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_missing_required_parameter() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool without required 'message' parameter
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when calling echo without message parameter"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_missing_parameters() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool without parameters
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when calling calculate without parameters"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_invalid_operation() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with invalid operation
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 10.0,
                "b": 5.0,
                "operation": "invalid_operation"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(result.is_err(), "Expected error for invalid operation");

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_wrong_type_for_numbers() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with string instead of number
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": "not a number",
                "b": 5.0,
                "operation": "add"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(result.is_err(), "Expected error for wrong type");

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_partial_parameters() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with only one operand
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 10.0,
                "operation": "add"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool");

    // Should return an error
    assert!(result.is_err(), "Expected error for missing 'b' parameter");

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_echo_wrong_parameter_type() {
    let client = spawn_test_server_or_panic().await;

    // Call echo tool with number instead of string
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: json_args!("message": 12345),
        }),
    )
    .await
    .expect("Timed out calling tool");

    // May return error or coerce to string - behavior depends on implementation
    // Either way it shouldn't panic
    // Just verify we got a response (error or success)
    let _ = result;

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_read_nonexistent_resource() {
    let client = spawn_test_server_or_panic().await;

    // Try to read a resource that doesn't exist
    let result = timeout(
        TOOL_TIMEOUT,
        client.read_resource(rmcp::model::ReadResourceRequestParam {
            uri: "nonexistent://resource".to_string(),
        }),
    )
    .await
    .expect("Timed out reading resource");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when reading nonexistent resource"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_get_nonexistent_prompt() {
    let client = spawn_test_server_or_panic().await;

    // Try to get a prompt that doesn't exist
    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(rmcp::model::GetPromptRequestParam {
            name: "nonexistent_prompt".to_string(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out getting prompt");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when getting nonexistent prompt"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_prompt_missing_required_arguments() {
    let client = spawn_test_server_or_panic().await;

    // Try to get code_review prompt without required arguments
    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(rmcp::model::GetPromptRequestParam {
            name: "code_review".to_string(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out getting prompt");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when code_review prompt is called without arguments"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_prompt_partial_arguments() {
    let client = spawn_test_server_or_panic().await;

    // Try to get code_review prompt with only language (missing code)
    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(rmcp::model::GetPromptRequestParam {
            name: "code_review".to_string(),
            arguments: prompt_args(&[("language", "rust")]),
        }),
    )
    .await
    .expect("Timed out getting prompt");

    // Should return an error
    assert!(
        result.is_err(),
        "Expected error when code_review prompt is called with partial arguments"
    );

    // Clean up
    let _ = client.cancel().await;
}
