//! Resource and prompt integration tests.
//!
//! Additional integration tests for MCP resources and prompts.

use crate::common::{TOOL_TIMEOUT, prompt_args, spawn_test_server_or_panic};
use tokio::time::timeout;

#[tokio::test]
async fn test_list_resources() {
    let client = spawn_test_server_or_panic().await;

    // Get all resources
    let resources_result = timeout(TOOL_TIMEOUT, client.list_all_resources()).await;
    assert!(resources_result.is_ok(), "Timed out listing resources");
    let resources = resources_result.unwrap().expect("Failed to list resources");

    // Should have at least one resource
    assert!(!resources.is_empty(), "Expected at least one resource");

    // Verify server://info resource exists
    let has_server_info = resources.iter().any(|r| r.uri.contains("server://info"));
    assert!(
        has_server_info,
        "server://info resource not found. Found: {:?}",
        resources.iter().map(|r| &r.uri).collect::<Vec<_>>()
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_read_server_info_resource() {
    let client = spawn_test_server_or_panic().await;

    // Read the server://info resource
    let result = timeout(
        TOOL_TIMEOUT,
        client.read_resource(rmcp::model::ReadResourceRequestParam {
            uri: "server://info".to_string(),
        }),
    )
    .await
    .expect("Timed out reading resource")
    .expect("Failed to read server://info resource");

    // Verify response contains expected fields
    assert!(!result.contents.is_empty(), "Resource returned no content");

    let content = &result.contents[0];
    let text = match content {
        rmcp::model::ResourceContents::TextResourceContents { text, .. } => text.clone(),
        rmcp::model::ResourceContents::BlobResourceContents { .. } => {
            panic!("Expected text content")
        }
    };

    // Parse JSON and verify structure
    let info: serde_json::Value = serde_json::from_str(&text).expect("Invalid JSON in server info");
    assert!(info.get("name").is_some(), "Missing 'name' field");
    assert!(info.get("version").is_some(), "Missing 'version' field");
    assert!(
        info.get("capabilities").is_some(),
        "Missing 'capabilities' field"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_server_info_resource_contains_transport() {
    let client = spawn_test_server_or_panic().await;

    // Read the server://info resource
    let result = timeout(
        TOOL_TIMEOUT,
        client.read_resource(rmcp::model::ReadResourceRequestParam {
            uri: "server://info".to_string(),
        }),
    )
    .await
    .expect("Timed out reading resource")
    .expect("Failed to read server://info resource");

    let content = &result.contents[0];
    let text = match content {
        rmcp::model::ResourceContents::TextResourceContents { text, .. } => text.clone(),
        rmcp::model::ResourceContents::BlobResourceContents { .. } => {
            panic!("Expected text content")
        }
    };

    // Parse JSON and verify transport field
    let info: serde_json::Value = serde_json::from_str(&text).expect("Invalid JSON in server info");
    assert!(
        info.get("transport").is_some(),
        "Missing 'transport' field in server info"
    );

    // Should indicate stdio transport
    let transport = info.get("transport").unwrap().as_str().unwrap_or("");
    assert!(
        transport.contains("stdio"),
        "Expected stdio transport, got: {}",
        transport
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_list_prompts() {
    let client = spawn_test_server_or_panic().await;

    // Get all prompts
    let prompts_result = timeout(TOOL_TIMEOUT, client.list_all_prompts()).await;
    assert!(prompts_result.is_ok(), "Timed out listing prompts");
    let prompts = prompts_result.unwrap().expect("Failed to list prompts");

    // Should have at least one prompt
    assert!(!prompts.is_empty(), "Expected at least one prompt");

    // Verify code_review prompt exists
    let has_code_review = prompts.iter().any(|p| p.name == "code_review");
    assert!(
        has_code_review,
        "code_review prompt not found. Found: {:?}",
        prompts.iter().map(|p| &p.name).collect::<Vec<_>>()
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_code_review_prompt_has_arguments() {
    let client = spawn_test_server_or_panic().await;

    // Get all prompts
    let prompts = timeout(TOOL_TIMEOUT, client.list_all_prompts())
        .await
        .expect("Timed out listing prompts")
        .expect("Failed to list prompts");

    // Find code_review prompt
    let code_review = prompts.iter().find(|p| p.name == "code_review");
    assert!(code_review.is_some(), "code_review prompt not found");

    let code_review = code_review.unwrap();

    // Verify it has arguments defined
    assert!(
        code_review.arguments.is_some(),
        "code_review prompt should have arguments defined"
    );

    let arguments = code_review.arguments.as_ref().unwrap();
    let arg_names: Vec<&str> = arguments.iter().map(|a| a.name.as_str()).collect();

    assert!(
        arg_names.contains(&"language"),
        "code_review should have 'language' argument"
    );
    assert!(
        arg_names.contains(&"code"),
        "code_review should have 'code' argument"
    );

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_get_code_review_prompt() {
    let client = spawn_test_server_or_panic().await;

    // Get the code_review prompt with arguments
    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(rmcp::model::GetPromptRequestParam {
            name: "code_review".to_string(),
            arguments: prompt_args(&[
                ("language", "rust"),
                ("code", "fn main() { println!(\"Hello\"); }"),
            ]),
        }),
    )
    .await
    .expect("Timed out getting prompt")
    .expect("Failed to get code_review prompt");

    // Verify response
    assert!(!result.messages.is_empty(), "Prompt returned no messages");

    // Verify the message contains the code
    let message_content = &result.messages[0].content;
    match message_content {
        rmcp::model::PromptMessageContent::Text { text } => {
            assert!(
                text.contains("println"),
                "Prompt message should contain the code"
            );
            assert!(
                text.contains("rust"),
                "Prompt message should reference the language"
            );
        }
        _ => panic!("Expected text content in prompt message"),
    }

    // Clean up
    let _ = client.cancel().await;
}

#[tokio::test]
async fn test_get_code_review_prompt_different_language() {
    let client = spawn_test_server_or_panic().await;

    // Get the code_review prompt with Python code
    let result = timeout(
        TOOL_TIMEOUT,
        client.get_prompt(rmcp::model::GetPromptRequestParam {
            name: "code_review".to_string(),
            arguments: prompt_args(&[
                ("language", "python"),
                ("code", "def hello():\n    print('Hello')"),
            ]),
        }),
    )
    .await
    .expect("Timed out getting prompt")
    .expect("Failed to get code_review prompt");

    // Verify response
    assert!(!result.messages.is_empty(), "Prompt returned no messages");

    // Verify the message contains the code
    let message_content = &result.messages[0].content;
    match message_content {
        rmcp::model::PromptMessageContent::Text { text } => {
            assert!(
                text.contains("print"),
                "Prompt message should contain the Python code"
            );
            assert!(
                text.contains("python"),
                "Prompt message should reference Python"
            );
        }
        _ => panic!("Expected text content in prompt message"),
    }

    // Clean up
    let _ = client.cancel().await;
}
