//! Custom Tool with Validation Example
//!
//! This example demonstrates advanced MCP tool implementation with comprehensive
//! parameter validation, structured data handling, and robust error handling.
//!
//! ## What This Example Shows
//!
//! 1. **Complex Parameter Structures**: Nested types with validation rules
//! 2. **Custom Validation Logic**: Beyond basic type checking with business rules
//! 3. **Multiple Validation Techniques**: Format validation, range checking, enum constraints
//! 4. **Structured Error Handling**: Clear error messages for different validation failures
//! 5. **Real-World Scenarios**: Practical validation examples (email, address, product configuration)
//!
//! ## Key Concepts Demonstrated
//!
//! - **Parameter Schema Design**: Using JsonSchema derive for automatic schema generation
//! - **Custom Validation Functions**: Creating reusable validation logic
//! - **Error Message Clarity**: Providing helpful error messages for users
//! - **Nested Structure Validation**: Validating complex hierarchical data
//! - **Business Rule Enforcement**: Implementing domain-specific validation logic
//!
//! ## Running This Example
//!
//! ```bash
//! cargo run --example custom_tool
//! ```
//!
//! The server will start on stdio and you can interact with it using any MCP client.

pub mod models;
pub mod service;
pub mod validation;

use rmcp::ServiceExt;

pub use models::*;
pub use service::*;
pub use validation::*;

/// Main function for the custom validation example
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create the custom validation service
    let service = CustomValidationService::new();

    println!("🔍 Custom Validation MCP Server Example");
    println!("This example demonstrates advanced validation patterns:");
    println!("  • Email format and domain validation");
    println!("  • Address format validation with country-specific rules");
    println!("  • Role-based access control for priorities");
    println!("  • Complex order validation with multiple products");
    println!("  • Shared state tracking with operation counts");
    println!();
    println!("Available tools:");
    println!("  • validate_email - Validate email addresses");
    println!("  • validate_address - Validate postal addresses");
    println!("  • validate_order - Validate complete orders");
    println!("  • validate_priority - Validate priority levels");
    println!("  • get_operation_count - Get operation statistics");
    println!();
    println!("Starting MCP server on stdio...");

    // Serve using stdio transport
    let transport = (tokio::io::stdin(), tokio::io::stdout());
    service.serve(transport).await?;

    Ok(())
}
