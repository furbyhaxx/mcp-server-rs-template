//! Error types for the rmcp-starter-template.
//!
//! This module defines the error types used throughout the template. All errors
//! are consolidated into a single [`TemplateError`] enum for consistent error
//! handling across modules.

use thiserror::Error;

/// The result type used throughout the template.
pub type Result<T> = std::result::Result<T, TemplateError>;

/// The main error type for the rmcp-starter-template.
///
/// This enum consolidates errors from all modules (configuration, logging,
/// transport, and MCP service). It uses thiserror for clean error handling
/// and provides context for debugging.
///
/// # Examples
///
/// ```no_run
/// use rmcp_starter_template::{Result, TemplateError};
///
/// fn might_fail() -> Result<()> {
///     Err(TemplateError::Service {
///         message: "service initialization failed".into()
///     })
/// }
/// ```
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum TemplateError {
    /// Configuration error occurred while loading or parsing configuration files.
    ///
    /// This typically happens when:
    /// - Configuration file has invalid TOML syntax
    /// - Required configuration fields are missing
    /// - Environment variables have invalid values
    /// - Configuration values don't match expected types
    ///
    /// Note: The error is boxed to reduce the size of the Result type on the stack.
    /// The `#[source]` attribute enables error source chaining for debugging.
    #[error("configuration error")]
    Config(#[source] Box<figment::Error>),

    /// Logging system initialization or operation failed.
    ///
    /// This can occur when:
    /// - Cannot create log directory
    /// - Insufficient permissions for log file
    /// - Invalid log level specified
    /// - Logging subscriber already initialized
    #[error("logging error: {message}")]
    Logging {
        /// Detailed error message
        message: String,
    },

    /// I/O error occurred during file or stream operations.
    ///
    /// This wraps standard I/O errors from:
    /// - Log file operations
    /// - Configuration file reading
    /// - Other file system operations
    #[error("I/O error")]
    Io(#[from] std::io::Error),

    /// Transport layer error occurred.
    ///
    /// This happens when:
    /// - Cannot bind to network port for HTTP transport
    /// - Stdio transport encounters stream errors
    /// - Transport initialization fails
    #[error("transport error: {message}")]
    Transport {
        /// Detailed error message
        message: String,
    },

    /// MCP service error occurred.
    ///
    /// This can happen when:
    /// - Service initialization fails
    /// - Tool registration encounters problems
    /// - Protocol-level errors occur
    #[error("service error: {message}")]
    Service {
        /// Detailed error message
        message: String,
    },
}

// Manual From implementation for figment::Error (boxed to reduce stack size)
impl From<figment::Error> for TemplateError {
    fn from(err: figment::Error) -> Self {
        TemplateError::Config(Box::new(err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_error_from_figment() {
        // This test verifies #[from] works correctly for figment::Error
        let figment_error = figment::Error::from("test error");
        let template_error: TemplateError = figment_error.into();

        match template_error {
            TemplateError::Config(_) => {} // Success
            _ => panic!("Expected Config variant"),
        }
    }

    #[test]
    fn test_io_error_from_std() {
        // This test verifies #[from] works correctly for std::io::Error
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "test");
        let template_error: TemplateError = io_error.into();

        match template_error {
            TemplateError::Io(_) => {} // Success
            _ => panic!("Expected Io variant"),
        }
    }

    #[test]
    fn test_logging_error_display() {
        let logging_err = TemplateError::Logging {
            message: "failed to initialize logging".into(),
        };
        let display = logging_err.to_string();
        assert!(display.contains("logging error"));
        assert!(display.contains("failed to initialize logging"));
    }

    #[test]
    fn test_transport_error_display() {
        let transport_err = TemplateError::Transport {
            message: "cannot bind to port 3000".into(),
        };
        let display = transport_err.to_string();
        assert!(display.contains("transport error"));
        assert!(display.contains("cannot bind to port 3000"));
    }

    #[test]
    fn test_service_error_display() {
        let service_err = TemplateError::Service {
            message: "service initialization failed".into(),
        };
        let display = service_err.to_string();
        assert!(display.contains("service error"));
        assert!(display.contains("service initialization failed"));
    }

    #[test]
    fn test_result_type_alias() {
        // Verify Result<T> type alias works as expected
        fn returns_result() -> Result<i32> {
            Ok(42)
        }

        fn returns_error() -> Result<i32> {
            Err(TemplateError::Service {
                message: "test".into(),
            })
        }

        assert!(returns_result().is_ok());
        assert!(returns_error().is_err());
    }

    // ============================================================
    // Step 7.1.2.1: Test error message formatting (Display trait)
    // ============================================================

    #[test]
    fn test_config_error_display() {
        // Config variant should display "configuration error"
        let figment_error = figment::Error::from("invalid configuration value");
        let config_err: TemplateError = figment_error.into();
        let display = config_err.to_string();

        assert!(
            display.contains("configuration error"),
            "Config error display should contain 'configuration error', got: {}",
            display
        );
    }

    #[test]
    fn test_io_error_display() {
        // Io variant should display "I/O error"
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let io_err: TemplateError = io_error.into();
        let display = io_err.to_string();

        assert!(
            display.contains("I/O error"),
            "Io error display should contain 'I/O error', got: {}",
            display
        );
    }

    #[test]
    fn test_error_messages_with_empty_strings() {
        // Test that empty message strings still produce valid Display output
        let logging_err = TemplateError::Logging {
            message: String::new(),
        };
        let transport_err = TemplateError::Transport {
            message: String::new(),
        };
        let service_err = TemplateError::Service {
            message: String::new(),
        };

        // All should still produce valid strings containing the error type prefix
        assert!(
            logging_err.to_string().contains("logging error"),
            "Logging error with empty message should still contain 'logging error'"
        );
        assert!(
            transport_err.to_string().contains("transport error"),
            "Transport error with empty message should still contain 'transport error'"
        );
        assert!(
            service_err.to_string().contains("service error"),
            "Service error with empty message should still contain 'service error'"
        );
    }

    // ============================================================
    // Step 7.1.2.2: Test error source chaining
    // ============================================================

    #[test]
    fn test_config_error_has_source() {
        use std::error::Error;

        // Create a Config error from figment::Error
        let original_message = "missing required field";
        let figment_error = figment::Error::from(original_message);
        let config_err: TemplateError = figment_error.into();

        // Verify source() returns the underlying figment::Error
        let source = config_err.source();
        assert!(
            source.is_some(),
            "Config error should have a source (the boxed figment::Error)"
        );

        // Verify the source contains the original error message
        let source_display = source.unwrap().to_string();
        assert!(
            source_display.contains(original_message),
            "Source error should contain original message '{}', got: {}",
            original_message,
            source_display
        );
    }

    #[test]
    fn test_io_error_has_source() {
        use std::error::Error;

        // Create an Io error from std::io::Error
        let original_message = "permission denied";
        let io_error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, original_message);
        let io_err: TemplateError = io_error.into();

        // Verify source() returns the underlying io::Error
        let source = io_err.source();
        assert!(
            source.is_some(),
            "Io error should have a source (the original io::Error)"
        );

        // Verify the source contains the original error message
        let source_display = source.unwrap().to_string();
        assert!(
            source_display.contains(original_message),
            "Source error should contain original message '{}', got: {}",
            original_message,
            source_display
        );
    }

    #[test]
    fn test_logging_error_no_source() {
        use std::error::Error;

        let logging_err = TemplateError::Logging {
            message: "failed to initialize".into(),
        };

        // Logging variant has no underlying source error
        assert!(
            logging_err.source().is_none(),
            "Logging error should have no source"
        );
    }

    #[test]
    fn test_transport_error_no_source() {
        use std::error::Error;

        let transport_err = TemplateError::Transport {
            message: "connection refused".into(),
        };

        // Transport variant has no underlying source error
        assert!(
            transport_err.source().is_none(),
            "Transport error should have no source"
        );
    }

    #[test]
    fn test_service_error_no_source() {
        use std::error::Error;

        let service_err = TemplateError::Service {
            message: "tool not found".into(),
        };

        // Service variant has no underlying source error
        assert!(
            service_err.source().is_none(),
            "Service error should have no source"
        );
    }

    // ============================================================
    // Step 7.1.2.3: Test conversion from underlying error types
    // ============================================================

    #[test]
    fn test_io_error_preserves_error_kind() {
        // Test that various io::ErrorKind values are properly converted
        let error_kinds = [
            (std::io::ErrorKind::NotFound, "NotFound"),
            (std::io::ErrorKind::PermissionDenied, "PermissionDenied"),
            (std::io::ErrorKind::AlreadyExists, "AlreadyExists"),
            (std::io::ErrorKind::InvalidInput, "InvalidInput"),
        ];

        for (kind, kind_name) in error_kinds {
            let io_error = std::io::Error::new(kind, "test error");
            let template_error: TemplateError = io_error.into();

            // Verify it's an Io variant
            match &template_error {
                TemplateError::Io(inner) => {
                    assert_eq!(
                        inner.kind(),
                        kind,
                        "Io error should preserve ErrorKind::{kind_name}"
                    );
                }
                _ => panic!("Expected Io variant for ErrorKind::{kind_name}"),
            }
        }
    }

    #[test]
    fn test_figment_error_preserves_message() {
        // Test that the original figment error message is preserved
        let test_message = "configuration key 'server.port' is missing";
        let figment_error = figment::Error::from(test_message);
        let template_error: TemplateError = figment_error.into();

        // Verify it's a Config variant and the inner error contains the message
        match &template_error {
            TemplateError::Config(boxed_err) => {
                let inner_display = boxed_err.to_string();
                assert!(
                    inner_display.contains(test_message),
                    "Config inner error should contain '{}', got: {}",
                    test_message,
                    inner_display
                );
            }
            _ => panic!("Expected Config variant"),
        }
    }

    #[test]
    fn test_conversion_does_not_lose_debug_info() {
        // Verify that Debug trait implementation provides useful output
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "debug test");
        let template_error: TemplateError = io_error.into();

        let debug_output = format!("{:?}", template_error);

        // Debug output should contain variant name and inner error info
        assert!(
            debug_output.contains("Io"),
            "Debug output should contain 'Io', got: {}",
            debug_output
        );
    }
}
