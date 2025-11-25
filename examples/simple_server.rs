//! # Simple MCP Server Example
//!
//! This is a minimal, self-contained MCP (Model Context Protocol) server that demonstrates
//! the core patterns and concepts needed to build your own MCP servers in Rust using the rmcp SDK.
//!
//! ## What This Example Demonstrates
//!
//! 1. **Basic MCP Service Structure**: How to create a service that implements the required traits
//! 2. **Tool Implementation**: How to create a callable tool with parameters and validation
//! 3. **Shared State Management**: How to use `Arc<Mutex<T>>` for stateful operations
//! 4. **Stdio Transport**: The simplest transport method for local development and Claude Desktop
//! 5. **Error Handling**: Proper error handling patterns for MCP tools
//! 6. **Async Runtime**: How to set up tokio runtime for async MCP operations
//!
//! ## Key MCP Concepts Explained
//!
//! ### MCP Services
//! An MCP service is a Rust struct that implements the `ServerHandler` trait. This trait
//! defines how your server responds to MCP protocol requests from clients like Claude Desktop.
//!
//! ### Tools
//! Tools are callable functions that clients can invoke. They:
//! - Accept structured parameters (validated JSON)
//! - Perform business logic
//! - Return structured responses
//! - Are automatically discovered via the `#[tool]` macro
//!
//! ### Transports
//! Transports handle the communication between MCP clients and servers:
//! - **stdio**: Uses stdin/stdout - perfect for Claude Desktop and local development
//! - **HTTP**: Uses HTTP with Server-Sent Events - for remote clients
//!
//! ### Shared State
//! MCP services need to handle concurrent requests safely. `Arc<Mutex<T>>` allows:
//! - Multiple concurrent tool calls
//! - Safe shared mutable state
//! - Atomic operations on shared data
//!
//! ## Usage
//!
//! Run this example with:
//!
//! ```bash
//! cargo run --example simple_server
//! ```
//!
//! The server will start and wait for MCP protocol messages on stdin.
//! To test it with Claude Desktop, add this to your claude_desktop_config.json:
//!
//! ```json
//! {
//!   "mcpServers": {
//!     "simple-server": {
//!       "command": "cargo",
//!       "args": [
//!         "run",
//!         "--example",
//!         "simple_server",
//!         "--manifest-path",
//!         "/path/to/rmcp-starter-template/Cargo.toml"
//!       ]
//!     }
//!   }
//! }
//! ```
//!
//! ## Learning Path
//!
//! After understanding this example, explore the full template to learn about:
//! - Configuration management (TOML files, environment variables)
//! - Production logging with rotation
//! - Multiple transport options
//! - Resources and prompts (beyond just tools)
//! - Comprehensive error handling
//! - CLI argument parsing

use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ServerCapabilities, ServerInfo},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use std::sync::Arc;
use tokio::io::{stdin, stdout};
use tokio::sync::Mutex;

/// Parameters for the add_numbers tool.
///
/// This struct defines the input parameters for our addition tool.
/// Even for simple tools, using parameter structs is important because:
/// - Enables automatic JSON schema generation for clients
/// - Provides type safety and validation
/// - Makes the tool self-documenting
/// - Follows MCP best practices
///
/// The `JsonSchema` derive macro automatically generates
/// JSON schema that MCP clients can use for validation and UI generation.
#[derive(Debug, JsonSchema, serde::Deserialize, serde::Serialize)]
pub struct AddNumbersParams {
    /// First number to add
    ///
    /// This is the left operand in the addition operation.
    /// Any valid i32 value is accepted, including negative numbers.
    pub a: i32,

    /// Second number to add
    ///
    /// This is the right operand in the addition operation.
    /// Any valid i32 value is accepted, including negative numbers.
    pub b: i32,
}

/// SimpleService - A minimal MCP service demonstrating core patterns.
///
/// This service shows the essential structure of an MCP server:
/// 1. Implements `Clone` trait (required by rmcp for concurrent handling)
/// 2. Uses shared state with `Arc<Mutex<T>>` for thread-safe operations
/// 3. Includes a `ToolRouter` for automatic tool discovery and routing
///
/// The shared counter demonstrates how to maintain state across multiple
/// tool invocations, which is useful for:
/// - Rate limiting
/// - Usage tracking
/// - Caching results
/// - Session management
#[derive(Clone)]
pub struct SimpleService {
    /// Shared counter that tracks how many operations have been performed
    ///
    /// `Arc<Mutex<T>>` is used because:
    /// - `Arc`: Allows multiple ownership across threads (needed for concurrent requests)
    /// - `Mutex`: Provides interior mutability and thread-safe access to the counter
    /// - `i32`: The actual counter value
    ///
    /// Every time a tool is called, we'll increment this counter to demonstrate
    /// stateful operations in MCP services.
    operation_count: Arc<Mutex<i32>>,

    /// Tool router for automatic tool discovery and routing
    ///
    /// The `ToolRouter<Self>` type is automatically generated by the `#[tool_router]`
    /// macro below. It handles:
    /// - Tool registration and discovery
    /// - Parameter validation and extraction
    /// - Response formatting
    /// - Error handling
    tool_router: ToolRouter<Self>,
}

impl SimpleService {
    /// Create a new SimpleService instance.
    ///
    /// This constructor initializes the service with:
    /// - A counter starting at 0
    /// - An automatically generated tool router from the `#[tool_router]` impl block
    ///
    /// # Returns
    ///
    /// A new `SimpleService` instance ready to serve MCP requests.
    pub fn new() -> Self {
        Self {
            operation_count: Arc::new(Mutex::new(0)),
            tool_router: Self::tool_router(),
        }
    }

    /// Get the current operation count.
    ///
    /// This is a helper method that demonstrates how to safely access
    /// shared state from within the service. It shows the proper pattern
    /// for working with `Arc<Mutex<T>>`:
    ///
    /// 1. Acquire the mutex lock with `.lock().await`
    /// 2. Work with the protected data
    /// 3. The lock is automatically released when the scope ends
    ///
    /// # Returns
    ///
    /// The current operation count as an i32.
    pub async fn get_operation_count(&self) -> i32 {
        let counter = self.operation_count.lock().await;
        *counter
    }
}

impl Default for SimpleService {
    /// Default implementation for SimpleService.
    ///
    /// This allows using `SimpleService::default()` as an alternative
    /// to `SimpleService::new()`, which is convenient in some contexts.
    fn default() -> Self {
        Self::new()
    }
}

/// Implement the ServerHandler trait for MCP protocol compliance.
///
/// The `#[tool_handler]` macro tells rmcp that this impl block contains
/// MCP protocol handler methods. The `ServerHandler` trait defines the
/// core protocol methods that every MCP server must implement.
///
/// Currently, we only implement `get_info()` which provides server metadata
/// to MCP clients. Other methods like `list_tools`, `call_tool`, etc.
/// are automatically handled by the `#[tool_router]` macro.
#[tool_handler]
impl ServerHandler for SimpleService {
    /// Get server information and capabilities.
    ///
    /// This method is called by MCP clients to discover what the server
    /// supports and how to interact with it. It returns:
    ///
    /// - `instructions`: Human-readable description of the server
    /// - `capabilities`: What MCP features the server supports (tools, resources, prompts)
    ///
    /// # Returns
    ///
    /// A `ServerInfo` struct containing server metadata and capabilities.
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            // Brief description that appears in Claude Desktop and other MCP clients
            instructions: Some(
                "A simple MCP server that demonstrates basic tool implementation with shared state. \
                 Use the 'add_numbers' tool to perform addition operations."
                    .to_string(),
            ),
            // Declare that this server supports tools (but not resources or prompts)
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            // Use default values for other fields (name, version, etc.)
            ..Default::default()
        }
    }
}

/// Implement the tool router for automatic tool discovery.
///
/// The `#[tool_router]` macro generates a `ToolRouter<Self>` that:
/// - Scans this impl block for `#[tool]` methods
/// - Generates the necessary routing logic
/// - Handles parameter extraction and validation
/// - Formats responses according to MCP protocol
///
/// Each method in this impl block should:
/// 1. Be marked with `#[tool]` with a description
/// 2. Accept parameters via the `Parameters` struct pattern
/// 3. Return a `Result<CallToolResult, ErrorData>`
/// 4. Be async (since MCP is inherently asynchronous)
#[tool_router]
impl SimpleService {
    /// Add two numbers together.
    ///
    /// This is our main tool that demonstrates the complete MCP tool pattern:
    /// - Parameter extraction and validation
    /// - Business logic execution
    /// - State management (incrementing operation counter)
    /// - Structured response formatting
    ///
    /// The `Parameters(params)` pattern automatically extracts and validates
    /// the JSON parameters sent by the MCP client.
    ///
    /// # Parameters
    ///
    /// * `params` - The addition parameters containing two numbers (a and b)
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing either:
    /// - Success: The sum of the two numbers and updated operation count
    /// - Error: If parameter validation fails
    #[tool(description = "Add two numbers together and return their sum")]
    pub async fn add_numbers(
        &self,
        Parameters(params): Parameters<AddNumbersParams>,
    ) -> Result<CallToolResult, ErrorData> {
        // Business logic: Perform the actual addition
        let sum = params.a + params.b;

        // State management: Increment the shared operation counter
        // This demonstrates thread-safe shared state handling
        let mut counter = self.operation_count.lock().await;
        *counter += 1;
        let operation_count = *counter;
        // Mutex lock is automatically released when this scope ends

        // Create a structured response that includes:
        // - The calculation result
        // - The input operands for verification
        // - The updated operation count
        let response = format!(
            "Calculation complete!\n\
             Operation: {} + {} = {}\n\
             Total operations performed: {}",
            params.a, params.b, sum, operation_count
        );

        // Return a successful response with the formatted text
        // The `CallToolResult::success()` method creates the proper MCP response format
        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            response,
        )]))
    }

    /// Get the current operation count.
    ///
    /// This tool demonstrates read-only access to shared state.
    /// It's a simple tool that doesn't accept any parameters
    /// and returns the current value of the operation counter.
    ///
    /// # Returns
    ///
    /// A `CallToolResult` containing the current operation count.
    #[tool(description = "Get the total number of operations performed so far")]
    pub async fn get_operation_count_tool(&self) -> Result<CallToolResult, ErrorData> {
        // Read the current operation count using our helper method
        let count = self.get_operation_count().await;

        // Format a user-friendly response
        let response = format!("Total operations performed: {}", count);

        // Return the successful response
        Ok(CallToolResult::success(vec![rmcp::model::Content::text(
            response,
        )]))
    }
}

/// Main function - Entry point for the MCP server.
///
/// This function demonstrates the complete server setup pattern:
/// 1. Create the service instance
/// 2. Set up the transport layer
/// 3. Start serving MCP requests
///
/// The `#[tokio::main]` attribute sets up the tokio async runtime,
/// which is required because MCP operations are inherently asynchronous.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Step 1: Create our MCP service
    //
    // The service contains our tools and shared state. In a real application,
    // you might pass configuration or dependencies to the service constructor.
    let service = SimpleService::new();

    // Step 2: Set up the stdio transport
    //
    // Stdio transport is the simplest and most common transport for MCP servers.
    // It uses stdin for receiving requests and stdout for sending responses.
    //
    // This transport is perfect for:
    // - Claude Desktop integration (most common use case)
    // - Local development and testing
    // - Process-based architectures where the client spawns the server
    //
    // For network-based scenarios, you would use HTTP transport instead.
    let transport = (stdin(), stdout());

    // Step 3: Start serving MCP requests
    //
    // The `serve()` method starts the MCP server and begins processing requests
    // from the transport. It will run until:
    // - The transport is closed (client disconnects)
    // - An unrecoverable error occurs
    // - The process receives a signal (SIGINT, SIGTERM)
    //
    // Each incoming request will be routed to the appropriate tool or handler
    // based on the MCP protocol message type.
    println!("Starting Simple MCP Server...");
    println!("Server is ready to receive requests via stdio transport.");

    // Start the server and wait for it to complete
    service.serve(transport).await?;

    // This line will only be reached if the server shuts down gracefully
    println!("Server shutdown complete.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_simple_service_creation() {
        // Test that we can create a new service instance
        let service = SimpleService::new();

        // Verify the initial state
        assert_eq!(service.get_operation_count().await, 0);
    }

    #[tokio::test]
    async fn test_add_numbers_calculation() {
        let service = SimpleService::new();
        let params = AddNumbersParams { a: 5, b: 3 };

        // Call the tool directly for testing
        let result = service
            .add_numbers(Parameters(params))
            .await
            .expect("Tool call should succeed");

        // Verify the result contains expected information
        assert!(result.content.len() > 0);
        let response_text = match &result.content[0].raw {
            rmcp::model::RawContent::Text(text) => &text.text,
            _ => panic!("Expected text content"),
        };
        assert!(response_text.contains("Total operations performed: 1"));
    }

    #[tokio::test]
    async fn test_operation_count_tracking() {
        let service = SimpleService::new();

        // Initially should be 0
        assert_eq!(service.get_operation_count().await, 0);

        // Perform an operation
        let params = AddNumbersParams { a: 1, b: 1 };
        service
            .add_numbers(Parameters(params))
            .await
            .expect("Tool call should succeed");

        // Count should be incremented
        assert_eq!(service.get_operation_count().await, 1);

        // Perform another operation
        let params = AddNumbersParams { a: 2, b: 2 };
        service
            .add_numbers(Parameters(params))
            .await
            .expect("Tool call should succeed");

        // Count should be incremented again
        assert_eq!(service.get_operation_count().await, 2);
    }

    #[test]
    fn test_server_info() {
        let service = SimpleService::new();
        let info = service.get_info();

        // Verify server information
        assert!(info.instructions.is_some());
        let instructions = info.instructions.unwrap();
        assert!(instructions.contains("simple MCP server"));

        // Verify capabilities
        assert!(info.capabilities.tools.is_some());
        // Resources and prompts should be None since we only enable tools
        assert!(info.capabilities.resources.is_none());
        assert!(info.capabilities.prompts.is_none());
    }
}
