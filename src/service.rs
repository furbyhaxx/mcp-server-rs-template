//! MCP service implementation for the rmcp-starter-template.
//!
//! This module provides a complete MCP service implementation with example tools,
//! resources, and prompts using the official rmcp rust-sdk.
//!
//! # Overview
//!
//! The `TemplateService` demonstrates key MCP patterns:
//! - **Tools**: Callable functions with parameters and structured responses
//! - **Resources**: Read-only data access for server metadata
//! - **Prompts**: User-controlled templates for AI assistant interactions
//! - **Shared State**: Thread-safe state management with `Arc<Mutex<T>>`
//!
//! # Usage
//!
//! Create a new service instance:
//! ```rust
//! use rmcp_starter_template::service::TemplateService;
//! let service = TemplateService::new();
//! ```
//!
//! The service implements `Clone` for use with the rmcp framework.
//! Tools are automatically discovered via the `#[tool_router]` macro.
//! Resources are implemented via the `ServerHandler` trait methods.
//!
//! # Tool Examples
//!
//! ## Simple Echo Tool
//! The `TemplateService` provides an echo tool that demonstrates basic tool implementation:
//!
//! ```ignore
//! #[tool(description = "Echo back the input message")]
//! pub async fn echo(&self, message: String) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
//!     Ok(rmcp::model::CallToolResult::success(vec![
//!         rmcp::model::Content::text(message),
//!     ]))
//! }
//! ```
//!
//! ## Stateful Counter Tool
//! The `TemplateService` also demonstrates stateful operations with an internal counter:
//!
//! ```ignore
//! #[tool(description = "Increment the counter by 1")]
//! pub async fn increment(&self) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
//!     let mut counter = self.counter.lock().await;
//!     *counter += 1;
//!     Ok(rmcp::model::CallToolResult::success(vec![
//!         rmcp::model::Content::text(counter.to_string()),
//!     ]))
//! }
//! ```
//!
//! # Resource Examples
//!
//! ## Server Info Resource
//! The service exposes a `server://info` resource that returns server metadata:
//!
//! ```text
//! Access the resource via MCP protocol:
//! URI: server://info
//! Returns JSON with: name, version, uptime_seconds, transport, capabilities
//! ```

use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{
        Annotated,
        GetPromptRequestParam,
        GetPromptResult,
        // Prompt-related types
        ListPromptsResult,
        ListResourcesResult,
        PaginatedRequestParam,
        Prompt,
        PromptArgument,
        PromptMessage,
        PromptMessageContent,
        PromptMessageRole,
        RawResource,
        ReadResourceRequestParam,
        ReadResourceResult,
        ResourceContents,
        ServerInfo,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

// Import the tools module for data structures
pub mod tools;

// Import the resources module for resource data structures
pub mod resources;

// Import the prompts module for prompt data structures
pub mod prompts;

/// TemplateService - A complete MCP service implementation with example tools and resources.
///
/// This service demonstrates key MCP patterns:
/// - Tools with the `#[tool]` macro for callable operations
/// - Resources via `ServerHandler` trait methods for read-only data access
/// - Shared state management with `Arc<Mutex<T>>`
///
/// # Usage
///
/// ```rust
/// use rmcp_starter_template::service::TemplateService;
/// let service = TemplateService::new();
/// // Use with transport: service.serve(transport).await?;
/// ```
#[derive(Clone)]
pub struct TemplateService {
    /// Shared counter for stateful operations
    counter: Arc<Mutex<i32>>,

    /// Server start time for uptime calculation
    start_time: Arc<Instant>,

    /// Transport type in use (for resource metadata)
    transport: Arc<String>,

    /// Tool router for MCP tool discovery and routing
    tool_router: ToolRouter<Self>,
}

impl TemplateService {
    /// Create a new TemplateService instance with default transport.
    ///
    /// Initializes the service with default state including:
    /// - Counter starting at 0
    /// - Start time set to current instant
    /// - Transport set to "stdio" (default)
    ///
    /// # Returns
    ///
    /// A new `TemplateService` instance ready for use.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a new TemplateService instance with a specified transport.
    ///
    /// Initializes the service with default state and the specified transport type.
    /// This is useful when you want the `server://info` resource to report the
    /// actual transport mechanism in use.
    ///
    /// # Arguments
    ///
    /// * `transport` - The transport type string (e.g., "stdio", "http")
    ///
    /// # Returns
    ///
    /// A new `TemplateService` instance configured with the specified transport.
    ///
    /// # Example
    ///
    /// ```rust
    /// use rmcp_starter_template::service::TemplateService;
    /// let service = TemplateService::with_transport("http");
    /// ```
    pub fn with_transport(transport: impl Into<String>) -> Self {
        Self {
            counter: Arc::new(Mutex::new(0)),
            start_time: Arc::new(Instant::now()),
            transport: Arc::new(transport.into()),
            tool_router: Self::tool_router(),
        }
    }

    /// Get the server uptime in seconds.
    ///
    /// Returns how long the server has been running since this service
    /// instance was created.
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    /// Get the transport type.
    ///
    /// Returns the transport mechanism this service is configured to use.
    pub fn transport(&self) -> &str {
        &self.transport
    }
}

impl Default for TemplateService {
    fn default() -> Self {
        Self {
            counter: Arc::new(Mutex::new(0)),
            start_time: Arc::new(Instant::now()),
            transport: Arc::new("stdio".to_string()),
            tool_router: Self::tool_router(),
        }
    }
}

#[tool_handler]
impl ServerHandler for TemplateService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("A production-ready Rust MCP server starter template".to_string()),
            capabilities: rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
            ..Default::default()
        }
    }

    /// List all available resources.
    ///
    /// Returns metadata for all resources exposed by this server.
    /// Currently exposes:
    /// - `server://info` - Server metadata including name, version, uptime
    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let server_info_resource = RawResource {
            uri: resources::uris::SERVER_INFO.to_string(),
            name: "Server Info".to_string(),
            title: Some("Server Information".to_string()),
            description: Some(
                "Server metadata including name, version, uptime, and capabilities".to_string(),
            ),
            mime_type: Some("application/json".to_string()),
            size: None,
            icons: None,
        };

        Ok(ListResourcesResult {
            resources: vec![Annotated {
                raw: server_info_resource,
                annotations: None,
            }],
            next_cursor: None,
        })
    }

    /// Read a specific resource by URI.
    ///
    /// Returns the contents of the requested resource.
    /// Supported URIs:
    /// - `server://info` - Returns JSON with server metadata
    async fn read_resource(
        &self,
        request: ReadResourceRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, ErrorData> {
        match request.uri.as_str() {
            resources::uris::SERVER_INFO => {
                let info = resources::ServerInfoData {
                    name: "rmcp-starter-template".to_string(),
                    version: env!("CARGO_PKG_VERSION").to_string(),
                    uptime_seconds: self.uptime_seconds(),
                    transport: self.transport().to_string(),
                    capabilities: vec![
                        "tools".to_string(),
                        "resources".to_string(),
                        "prompts".to_string(),
                    ],
                };

                // Serialization is infallible for ServerInfoData since all fields
                // are primitives that implement Serialize. This is defensive programming.
                let json = serde_json::to_string_pretty(&info).map_err(|e| {
                    ErrorData::internal_error(
                        format!("Failed to serialize server info: {}", e),
                        None,
                    )
                })?;

                Ok(ReadResourceResult {
                    contents: vec![ResourceContents::text(json, &request.uri)],
                })
            }
            _ => {
                // Resource not found - return error
                Err(ErrorData::invalid_params(
                    format!("Resource not found: {}", request.uri),
                    None,
                ))
            }
        }
    }

    /// List all available prompts.
    ///
    /// Returns metadata for all prompts exposed by this server.
    /// Currently exposes:
    /// - `code_review` - Generate a code review prompt for specified language and code
    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        let code_review_prompt = Prompt {
            name: prompts::names::CODE_REVIEW.to_string(),
            title: Some("Code Review".to_string()),
            description: Some(
                "Generate a code review prompt for a specific programming language".to_string(),
            ),
            arguments: Some(vec![
                PromptArgument {
                    name: "language".to_string(),
                    title: Some("Programming Language".to_string()),
                    description: Some("The programming language of the code to review".to_string()),
                    required: Some(true),
                },
                PromptArgument {
                    name: "code".to_string(),
                    title: Some("Code".to_string()),
                    description: Some("The code snippet to review".to_string()),
                    required: Some(true),
                },
            ]),
            icons: None,
        };

        Ok(ListPromptsResult {
            prompts: vec![code_review_prompt],
            next_cursor: None,
        })
    }

    /// Get a specific prompt by name with arguments.
    ///
    /// Returns the prompt messages for the requested prompt, populated
    /// with the provided arguments.
    /// Supported prompts:
    /// - `code_review` - Requires `language` and `code` arguments
    async fn get_prompt(
        &self,
        request: GetPromptRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResult, ErrorData> {
        match request.name.as_str() {
            prompts::names::CODE_REVIEW => {
                // Extract arguments from the request
                let args = request.arguments.as_ref().ok_or_else(|| {
                    ErrorData::invalid_params(
                        "Arguments required for code_review prompt. Expected: language, code",
                        None,
                    )
                })?;

                // Extract and validate the language argument
                let language = args
                    .get("language")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| {
                        ErrorData::invalid_params(
                            "Missing required argument 'language' for code_review prompt",
                            None,
                        )
                    })?;

                // Extract and validate the code argument
                let code = args.get("code").and_then(|v| v.as_str()).ok_or_else(|| {
                    ErrorData::invalid_params(
                        "Missing required argument 'code' for code_review prompt",
                        None,
                    )
                })?;

                // Build the code review prompt message
                let prompt_text = format!(
                    "Please review the following {} code. Provide feedback on:\n\
                     - Code quality and readability\n\
                     - Potential bugs or issues\n\
                     - Performance considerations\n\
                     - Best practices and suggestions for improvement\n\n\
                     ```{}\n{}\n```",
                    language, language, code
                );

                let message = PromptMessage {
                    role: PromptMessageRole::User,
                    content: PromptMessageContent::Text { text: prompt_text },
                };

                Ok(GetPromptResult {
                    description: Some(format!("Code review prompt for {} code", language)),
                    messages: vec![message],
                })
            }
            _ => {
                // Prompt not found - return error
                Err(ErrorData::invalid_params(
                    format!("Prompt not found: {}", request.name),
                    None,
                ))
            }
        }
    }
}

// Implement the AsRef trait for the tools module to access shared state
impl AsRef<Arc<Mutex<i32>>> for TemplateService {
    fn as_ref(&self) -> &Arc<Mutex<i32>> {
        &self.counter
    }
}

#[tool_router]
impl TemplateService {
    /// Echo back the input message.
    ///
    /// A simple tool that demonstrates basic tool implementation with
    /// a single string parameter and text response.
    ///
    /// # Arguments
    ///
    /// * `message` - The message to echo back
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the echoed message.
    #[tool(description = "Echo back the input message")]
    pub async fn echo(
        &self,
        Parameters(tools::EchoRequest { message }): Parameters<tools::EchoRequest>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::Content::text(format!("Echo: {}", message)),
        ]))
    }

    /// Perform mathematical calculations.
    ///
    /// A structured tool that demonstrates parameter validation, error handling,
    /// and structured JSON responses. Supports addition, subtraction, multiplication,
    /// and division operations.
    ///
    /// # Arguments
    ///
    /// * `params` - Calculator parameters including operands and operation
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the calculation result or error message.
    #[tool(description = "Perform mathematical calculations (add, subtract, multiply, divide)")]
    pub async fn calculate(
        &self,
        Parameters(params): Parameters<tools::CalculatorParams>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let result = match params.operation {
            tools::CalculatorOperation::Add => params.a + params.b,
            tools::CalculatorOperation::Subtract => params.a - params.b,
            tools::CalculatorOperation::Multiply => params.a * params.b,
            tools::CalculatorOperation::Divide => {
                if params.b == 0.0 {
                    return Ok(rmcp::model::CallToolResult::error(vec![
                        rmcp::model::Content::text("Division by zero is not allowed".to_string()),
                    ]));
                }
                params.a / params.b
            }
        };

        let operation_str = format!("{:?}", params.operation).to_lowercase();
        let calc_result = tools::CalculatorResult {
            result,
            operation: operation_str.clone(),
            operands: (params.a, params.b),
        };

        // Try to return structured JSON, fallback to text on error
        match serde_json::to_string_pretty(&calc_result) {
            Ok(json_str) => Ok(rmcp::model::CallToolResult::success(vec![
                rmcp::model::Content::text(format!("Calculation result: {}", json_str)),
            ])),
            Err(_) => Ok(rmcp::model::CallToolResult::success(vec![
                rmcp::model::Content::text(format!(
                    "{} {} {} = {}",
                    params.a,
                    match params.operation {
                        tools::CalculatorOperation::Add => "+",
                        tools::CalculatorOperation::Subtract => "-",
                        tools::CalculatorOperation::Multiply => "*",
                        tools::CalculatorOperation::Divide => "/",
                    },
                    params.b,
                    result
                )),
            ])),
        }
    }

    /// Get the current counter value.
    ///
    /// Returns the current value of the shared counter without modifying it.
    /// Demonstrates read-only access to shared state.
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the current counter value.
    #[tool(description = "Get the current counter value")]
    pub async fn get_counter(&self) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let counter = self.counter.lock().await;
        Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::Content::text(format!("Current counter value: {}", *counter)),
        ]))
    }

    /// Increment the counter by a specified amount.
    ///
    /// Atomically increments the shared counter and returns the new value.
    /// Demonstrates stateful operations with concurrent access safety.
    ///
    /// # Arguments
    ///
    /// * `amount` - Amount to increment the counter by (default: 1)
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the new counter value.
    #[tool(description = "Increment the counter by a specified amount")]
    pub async fn increment_counter(
        &self,
        Parameters(tools::IncrementRequest { amount }): Parameters<tools::IncrementRequest>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let increment_amount = amount.unwrap_or(1);
        let mut counter = self.counter.lock().await;
        *counter += increment_amount;
        Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::Content::text(format!(
                "Counter incremented by {}. New value: {}",
                increment_amount, *counter
            )),
        ]))
    }

    /// Reset the counter to zero.
    ///
    /// Resets the shared counter to zero and returns the reset value.
    /// Demonstrates state modification operations.
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the reset counter value (0).
    #[tool(description = "Reset the counter to zero")]
    pub async fn reset_counter(&self) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let mut counter = self.counter.lock().await;
        *counter = 0;
        Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::Content::text("Counter reset to 0".to_string()),
        ]))
    }
}

#[cfg(test)]
mod tests;
