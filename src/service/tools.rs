//! MCP tool data structures and types for the rmcp-starter-template.
//!
//! This module provides data structures and parameter types used by the MCP tools
//! implemented in the service module. These structures define the input parameters
//! for various tools that demonstrate different MCP patterns:
//!
//! - Simple echo functionality with string input/output
//! - Stateful counter with optional parameters
//! - Structured calculator with operation enumeration and validation
//!
//! # Examples
//!
//! ## Creating Tool Parameters
//!
//! ```rust
//! use rmcp_starter_template::service::tools::*;
//!
//! // Echo request parameters
//! let echo = EchoRequest {
//!     message: "Hello, MCP!".to_string(),
//! };
//!
//! // Calculator parameters
//! let calc = CalculatorParams {
//!     a: 10.0,
//!     b: 5.0,
//!     operation: CalculatorOperation::Add,
//! };
//!
//! // Counter increment with optional amount
//! let increment = IncrementRequest { amount: Some(3) };
//! ```
//!
//! # JSON Schema Support
//!
//! All parameter structures implement `JsonSchema` for automatic schema generation,
//! which MCP clients can use to validate input before sending tool requests.

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

/// Parameters for the echo tool.
///
/// This structure represents the input parameters for the echo tool,
/// which simply returns the provided message back to the caller.
/// It demonstrates the simplest MCP tool pattern with basic string input/output.
///
/// # Fields
///
/// * `message` - The text message to be echoed back
///
/// # Examples
///
/// ```rust
/// use rmcp_starter_template::service::tools::EchoRequest;
///
/// let request = EchoRequest {
///     message: "Hello, World!".to_string(),
/// };
/// assert_eq!(request.message, "Hello, World!");
/// ```
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct EchoRequest {
    /// The message to echo back
    ///
    /// This string will be returned unchanged by the echo tool.
    /// Can contain any text including spaces, punctuation, and Unicode characters.
    pub message: String,
}

/// Parameters for the increment_counter tool.
///
/// This structure defines input parameters for incrementing a shared counter
/// that demonstrates stateful MCP tool patterns using `Arc<Mutex<T>>`.
/// The counter persists across multiple tool invocations within the same service instance.
///
/// # Fields
///
/// * `amount` - Optional amount to increment by. If `None`, defaults to 1.
///
/// # Examples
///
/// ```rust
/// use rmcp_starter_template::service::tools::IncrementRequest;
///
/// // Increment by default amount (1)
/// let default_increment = IncrementRequest { amount: None };
///
/// // Increment by custom amount
/// let custom_increment = IncrementRequest { amount: Some(5) };
/// ```
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct IncrementRequest {
    /// Amount to increment the counter by (default: 1)
    ///
    /// If `Some(value)`, increments by the specified amount.
    /// If `None`, uses the default increment of 1.
    /// Supports positive and negative values for increment/decrement operations.
    pub amount: Option<i32>,
}

/// Calculator operation types for the calculate tool.
///
/// Enumeration defining the basic arithmetic operations supported by the calculator tool.
/// This demonstrates how to use enums with MCP tools for operation selection with validation.
///
/// The enum uses `#[serde(rename_all = "lowercase")]` to convert Rust's PascalCase
/// to lowercase strings in JSON, making the API more user-friendly for MCP clients.
///
/// # Variants
///
/// * `Add` - Add two numbers (a + b)
/// * `Subtract` - Subtract second number from first (a - b)
/// * `Multiply` - Multiply two numbers (a * b)
/// * `Divide` - Divide first number by second (a / b)
///
/// # Examples
///
/// ```rust
/// use rmcp_starter_template::service::tools::CalculatorOperation;
///
/// let op_add = CalculatorOperation::Add;
/// let op_divide = CalculatorOperation::Divide;
///
/// // Serialization to JSON
/// assert_eq!(serde_json::to_string(&op_add).unwrap(), "\"add\"");
/// ```
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CalculatorOperation {
    /// Add two numbers
    ///
    /// Performs addition: result = a + b
    Add,
    /// Subtract second number from first
    ///
    /// Performs subtraction: result = a - b
    Subtract,
    /// Multiply two numbers
    ///
    /// Performs multiplication: result = a * b
    Multiply,
    /// Divide first number by second
    ///
    /// Performs division: result = a / b
    /// Note: Division by zero should be handled by the tool implementation.
    Divide,
}

/// Parameters for the calculator tool.
///
/// This structure contains the input parameters for performing arithmetic calculations.
/// It demonstrates structured parameter handling with nested types and validation
/// in MCP tools.
///
/// # Fields
///
/// * `a` - First operand for the calculation
/// * `b` - Second operand for the calculation
/// * `operation` - The arithmetic operation to perform
///
/// # Examples
///
/// ```rust
/// use rmcp_starter_template::service::tools::{CalculatorParams, CalculatorOperation};
///
/// // Addition calculation
/// let add_params = CalculatorParams {
///     a: 10.5,
///     b: 5.2,
///     operation: CalculatorOperation::Add,
/// };
///
/// // Division calculation
/// let div_params = CalculatorParams {
///     a: 20.0,
///     b: 4.0,
///     operation: CalculatorOperation::Divide,
/// };
/// ```
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct CalculatorParams {
    /// First operand for the calculation
    ///
    /// The left-hand operand in the arithmetic operation.
    /// Supports any valid f64 value including integers and floating-point numbers.
    pub a: f64,
    /// Second operand for the calculation
    ///
    /// The right-hand operand in the arithmetic operation.
    /// For division operations, this should not be zero.
    pub b: f64,
    /// Operation to perform
    ///
    /// The arithmetic operation to execute on the operands.
    /// See [`CalculatorOperation`] for available operations.
    pub operation: CalculatorOperation,
}

/// Result from calculator operations.
///
/// This structure represents the output from calculator tool operations.
/// It demonstrates structured return types with comprehensive result information
/// including the calculation context for debugging and verification.
///
/// This type implements Serialize for JSON responses to MCP clients but does not
/// implement JsonSchema since it's a return type, not an input parameter type.
///
/// # Fields
///
/// * `result` - The calculated result value
/// * `operation` - String representation of the performed operation
/// * `operands` - Tuple containing the original input operands
///
/// # Examples
///
/// ```rust
/// use rmcp_starter_template::service::tools::CalculatorResult;
///
/// let result = CalculatorResult {
///     result: 15.0,
///     operation: "add".to_string(),
///     operands: (10.0, 5.0),
/// };
///
/// assert_eq!(result.result, 15.0);
/// assert_eq!(result.operands, (10.0, 5.0));
/// ```
#[derive(Debug, Deserialize, Serialize)]
pub struct CalculatorResult {
    /// The calculated result
    ///
    /// The numerical result of performing the arithmetic operation.
    /// May be special floating-point values like infinity for division by zero.
    pub result: f64,
    /// The operation that was performed
    ///
    /// String representation of the operation (e.g., "add", "subtract").
    /// Useful for logging and user display of the calculation performed.
    pub operation: String,
    /// Input operands for reference
    ///
    /// Tuple containing the original input operands (a, b) used in the calculation.
    /// Provides context for debugging and verification of the calculation.
    pub operands: (f64, f64),
}
