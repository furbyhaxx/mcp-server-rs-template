//! MCP prompt data structures and types for the rmcp-starter-template.
//!
//! This module provides data structures used by the MCP prompts
//! implemented in the service module.
//!
//! # MCP Prompts Overview
//!
//! Prompts in MCP are user-controlled templates that servers can expose
//! to AI assistants. Unlike tools (which perform actions) or resources
//! (which expose data), prompts provide pre-configured message templates
//! that users can invoke with arguments.
//!
//! # Implemented Prompts
//!
//! - **code_review** - Generate a code review prompt for a specific language

use serde::{Deserialize, Serialize};

/// Prompt name constants for this MCP server.
///
/// These names are used to identify prompts in the MCP protocol.
/// Clients use these names when requesting prompts via `prompts/get`.
pub mod names {
    /// Name for the code review prompt.
    ///
    /// This prompt generates a code review request for a given
    /// programming language and code snippet.
    pub const CODE_REVIEW: &str = "code_review";
}

/// Arguments for the code_review prompt.
///
/// This structure defines the expected arguments for the code review prompt.
/// It can be used for validation and deserialization of prompt arguments.
///
/// # Example
///
/// ```rust
/// use rmcp_starter_template::service::prompts::CodeReviewArgs;
///
/// let args = CodeReviewArgs {
///     language: "rust".to_string(),
///     code: "fn main() { println!(\"Hello\"); }".to_string(),
/// };
///
/// // Serialize to JSON for MCP protocol
/// let json = serde_json::to_string(&args).unwrap();
/// println!("{}", json);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeReviewArgs {
    /// The programming language of the code to review.
    ///
    /// This should be a recognizable language identifier such as
    /// "rust", "python", "javascript", "go", etc.
    pub language: String,

    /// The code snippet to review.
    ///
    /// This is the actual code that will be included in the
    /// code review prompt for analysis.
    pub code: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_review_args_serialization() {
        let args = CodeReviewArgs {
            language: "rust".to_string(),
            code: "fn main() {}".to_string(),
        };

        let json = serde_json::to_string(&args).unwrap();
        assert!(json.contains("\"language\":\"rust\""));
        assert!(json.contains("\"code\":\"fn main() {}\""));
    }

    #[test]
    fn test_code_review_args_deserialization() {
        let json = r#"{
            "language": "python",
            "code": "def hello(): pass"
        }"#;

        let args: CodeReviewArgs = serde_json::from_str(json).unwrap();
        assert_eq!(args.language, "python");
        assert_eq!(args.code, "def hello(): pass");
    }

    #[test]
    fn test_prompt_names() {
        assert_eq!(names::CODE_REVIEW, "code_review");
    }

    #[test]
    fn test_code_review_args_with_multiline_code() {
        let code = "fn main() {\n    println!(\"Hello\");\n}";
        let args = CodeReviewArgs {
            language: "rust".to_string(),
            code: code.to_string(),
        };

        // Roundtrip through JSON
        let json = serde_json::to_string(&args).unwrap();
        let deserialized: CodeReviewArgs = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.code, code);
    }
}
