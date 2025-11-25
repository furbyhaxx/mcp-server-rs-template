//! Unit tests for the service module.

use super::*;
use rmcp::handler::server::wrapper::Parameters;

#[tokio::test]
async fn test_service_creation() {
    let service = TemplateService::new();
    // Test that ServerHandler trait is implemented
    let server_info = service.get_info();
    assert!(server_info.instructions.is_some());
    assert!(server_info.capabilities.tools.is_some());
}

#[tokio::test]
async fn test_echo_tool() {
    let service = TemplateService::new();

    let result = service
        .echo(Parameters(tools::EchoRequest {
            message: "Hello, World!".to_string(),
        }))
        .await;
    assert!(result.is_ok());

    let content = result.unwrap().content;
    assert_eq!(content.len(), 1);
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert_eq!(text_content.text, "Echo: Hello, World!");
        }
        _ => panic!("Expected text content"),
    }
}

#[tokio::test]
async fn test_calculator_tool() {
    let service = TemplateService::new();

    // Test addition
    let params = tools::CalculatorParams {
        a: 5.0,
        b: 3.0,
        operation: tools::CalculatorOperation::Add,
    };

    let result = service.calculate(Parameters(params)).await;
    assert!(result.is_ok());

    let content = result.unwrap().content;
    assert_eq!(content.len(), 1);
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("8"));
            assert!(text_content.text.contains("add"));
        }
        _ => panic!("Expected text content"),
    }
}

#[tokio::test]
async fn test_calculator_divide_by_zero() {
    let service = TemplateService::new();

    let params = tools::CalculatorParams {
        a: 5.0,
        b: 0.0,
        operation: tools::CalculatorOperation::Divide,
    };

    let result = service.calculate(Parameters(params)).await;
    assert!(result.is_ok());

    // Should return an error result, not a protocol error
    let content = result.unwrap().content;
    assert_eq!(content.len(), 1);
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("Division by zero"));
        }
        _ => panic!("Expected text content"),
    }
}

#[tokio::test]
async fn test_all_counter_tools() {
    let service = TemplateService::new();

    // Test get_counter (initial value should be 0)
    let result = service.get_counter().await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("0"));
        }
        _ => panic!("Expected text content"),
    }

    // Test increment_counter with default amount (1)
    let result = service
        .increment_counter(Parameters(tools::IncrementRequest { amount: None }))
        .await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("1"));
        }
        _ => panic!("Expected text content"),
    }

    // Test increment_counter with custom amount
    let result = service
        .increment_counter(Parameters(tools::IncrementRequest { amount: Some(4) }))
        .await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("5"));
        }
        _ => panic!("Expected text content"),
    }

    // Test reset_counter
    let result = service.reset_counter().await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("reset to 0"));
        }
        _ => panic!("Expected text content"),
    }

    // Verify counter is actually reset
    let result = service.get_counter().await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("0"));
        }
        _ => panic!("Expected text content"),
    }
}

#[tokio::test]
async fn test_all_calculator_operations() {
    let service = TemplateService::new();

    // Test multiplication
    let params = tools::CalculatorParams {
        a: 6.0,
        b: 7.0,
        operation: tools::CalculatorOperation::Multiply,
    };
    let result = service.calculate(Parameters(params)).await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("42"));
            assert!(text_content.text.contains("multiply"));
        }
        _ => panic!("Expected text content"),
    }

    // Test subtraction
    let params = tools::CalculatorParams {
        a: 10.0,
        b: 3.0,
        operation: tools::CalculatorOperation::Subtract,
    };
    let result = service.calculate(Parameters(params)).await;
    assert!(result.is_ok());
    let content = result.unwrap().content;
    match &content[0].raw {
        rmcp::model::RawContent::Text(text_content) => {
            assert!(text_content.text.contains("7"));
            assert!(text_content.text.contains("subtract"));
        }
        _ => panic!("Expected text content"),
    }
}

// ========== Resource Tests ==========

#[test]
fn test_service_capabilities_include_all() {
    let service = TemplateService::new();
    let server_info = service.get_info();

    // Verify all capabilities are enabled
    assert!(server_info.capabilities.tools.is_some());
    assert!(server_info.capabilities.resources.is_some());
    assert!(server_info.capabilities.prompts.is_some());
}

#[test]
fn test_with_transport_constructor() {
    let service = TemplateService::with_transport("http");
    assert_eq!(service.transport(), "http");

    let service = TemplateService::new();
    assert_eq!(service.transport(), "stdio");
}

#[test]
fn test_uptime_tracking() {
    let service = TemplateService::new();
    // Uptime should be 0 or very small (less than 1 second)
    assert!(service.uptime_seconds() < 1);
}

#[test]
fn test_server_info_data_construction() {
    // Test that we can construct ServerInfoData correctly
    let service = TemplateService::with_transport("http");

    let info = resources::ServerInfoData {
        name: "rmcp-starter-template".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: service.uptime_seconds(),
        transport: service.transport().to_string(),
        capabilities: vec![
            "tools".to_string(),
            "resources".to_string(),
            "prompts".to_string(),
        ],
    };

    // Verify the data can be serialized to JSON
    let json = serde_json::to_string_pretty(&info).unwrap();
    assert!(json.contains("\"name\": \"rmcp-starter-template\""));
    assert!(json.contains("\"transport\": \"http\""));
    assert!(json.contains("\"capabilities\""));
}

#[test]
fn test_resource_uri_constant() {
    assert_eq!(resources::uris::SERVER_INFO, "server://info");
}

// ========== Prompt Tests ==========

// Note: Direct testing of list_prompts() and get_prompt() methods requires
// constructing a RequestContext, which has private fields and no Default
// implementation. The prompts are tested through:
// 1. Data structure tests in src/service/prompts.rs
// 2. Capability verification in test_service_capabilities_include_all
// 3. Integration tests when running with an MCP client
//
// The prompts module tests verify CodeReviewArgs serialization/deserialization.

#[test]
fn test_prompt_name_constant() {
    assert_eq!(prompts::names::CODE_REVIEW, "code_review");
}

#[test]
fn test_code_review_args_construction() {
    let args = prompts::CodeReviewArgs {
        language: "rust".to_string(),
        code: "fn main() {}".to_string(),
    };

    assert_eq!(args.language, "rust");
    assert_eq!(args.code, "fn main() {}");

    // Verify it can be serialized and deserialized
    let json = serde_json::to_string(&args).unwrap();
    let deserialized: prompts::CodeReviewArgs = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.language, args.language);
    assert_eq!(deserialized.code, args.code);
}
