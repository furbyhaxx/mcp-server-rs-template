//! Calculator tool integration tests.
//!
//! Step 7.2.1.3: Test calculator tool via stdio

use crate::common::{TOOL_TIMEOUT, extract_text_content, spawn_test_server_or_panic};
use crate::json_args;
use rmcp::model::CallToolRequestParam;
use tokio::time::timeout;

#[tokio::test]
async fn test_calculator_add() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool for addition
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 10.0,
                "b": 5.0,
                "operation": "add"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("15"),
        "Expected result 15 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_subtract() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool for subtraction
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 20.0,
                "b": 7.0,
                "operation": "subtract"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("13"),
        "Expected result 13 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_multiply() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool for multiplication
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 6.0,
                "b": 7.0,
                "operation": "multiply"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("42"),
        "Expected result 42 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_divide() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool for division
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 100.0,
                "b": 4.0,
                "operation": "divide"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("25"),
        "Expected result 25 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_negative_numbers() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with negative numbers
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": -10.0,
                "b": 3.0,
                "operation": "add"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("-7"),
        "Expected result -7 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_floating_point() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with floating point numbers
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 3.5,
                "b": 2.0,
                "operation": "multiply"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("7"),
        "Expected result 7 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_calculator_zero_operand() {
    let client = spawn_test_server_or_panic().await;

    // Call calculate tool with zero
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "calculate".into(),
            arguments: json_args!(
                "a": 0.0,
                "b": 5.0,
                "operation": "add"
            ),
        }),
    )
    .await
    .expect("Timed out calling tool")
    .expect("Failed to call calculate tool");

    // Verify response
    assert!(
        !result.is_error.unwrap_or(false),
        "Calculate tool returned error"
    );

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("5"),
        "Expected result 5 in response: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_counter_tools() {
    let client = spawn_test_server_or_panic().await;

    // Reset counter first
    let _ = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "reset_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out resetting counter")
    .expect("Failed to reset counter");

    // Get initial counter value
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "get_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out getting counter")
    .expect("Failed to get counter");

    let text = extract_text_content(&result.content);
    assert!(text.contains("0"), "Expected counter at 0: {}", text);

    // Increment counter
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "increment_counter".into(),
            arguments: json_args!("amount": 5),
        }),
    )
    .await
    .expect("Timed out incrementing counter")
    .expect("Failed to increment counter");

    let text = extract_text_content(&result.content);
    assert!(text.contains("5"), "Expected counter at 5: {}", text);

    // Verify with get_counter
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "get_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out getting counter")
    .expect("Failed to get counter");

    let text = extract_text_content(&result.content);
    assert!(text.contains("5"), "Expected counter still at 5: {}", text);

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_counter_increment_default() {
    let client = spawn_test_server_or_panic().await;

    // Reset counter
    let _ = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "reset_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out resetting counter")
    .expect("Failed to reset counter");

    // Increment without specifying amount (should use default of 1)
    let result = timeout(
        TOOL_TIMEOUT,
        client.call_tool(CallToolRequestParam {
            name: "increment_counter".into(),
            arguments: None,
        }),
    )
    .await
    .expect("Timed out incrementing counter")
    .expect("Failed to increment counter");

    let text = extract_text_content(&result.content);
    assert!(
        text.contains("1"),
        "Expected counter at 1 after default increment: {}",
        text
    );

    // Clean up
    let _ = client.cancel().await;
}
