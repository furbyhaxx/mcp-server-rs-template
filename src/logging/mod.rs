//! Logging system initialization for the rmcp-starter-template.
//!
//! This module provides production-ready logging with:
//! - File rotation (daily, hourly, minutely, or never)
//! - Multi-target output (console, file, or both)
//! - Non-blocking writes to prevent I/O latency
//! - Structured logging with tracing ecosystem
//! - Runtime log level control via RUST_LOG environment variable
//!
//! # Examples
//!
//! ## Basic Initialization
//!
//! ```no_run
//! use rmcp_starter_template::{Config, logging::init_logging};
//!
//! fn main() -> rmcp_starter_template::Result<()> {
//!     let config = Config::load()?;
//!
//!     // Initialize logging - must store guard!
//!     let _guard = init_logging(&config.logging)?;
//!
//!     tracing::info!("Application started");
//!
//!     // Guard ensures logs flush on program exit
//!     Ok(())
//! }
//! ```
//!
//! ## Structured Logging Examples
//!
//! ```no_run
//! use tracing::{info, debug, error};
//! # use std::error::Error;
//!
//! # fn example() -> Result<(), Box<dyn Error>> {
//! // Basic structured logging
//! info!(event = "startup", version = "0.1.0", "Server starting");
//!
//! // With multiple fields
//! debug!(
//!     user_id = 42,
//!     action = "login",
//!     ip_address = %"192.168.1.1",
//!     "User action recorded"
//! );
//!
//! # let err = std::io::Error::new(std::io::ErrorKind::Other, "example error");
//! // Error logging with context
//! error!(
//!     error = %err,
//!     operation = "database_query",
//!     "Operation failed"
//! );
//! # Ok(())
//! # }
//! ```
//!
//! ## Configuration
//!
//! Control logging via `config/default.toml`:
//!
//! ```toml
//! [logging]
//! level = "info"                      # trace, debug, info, warn, error
//! file = "logs/mcp-server.log"        # Log file path
//! targets = "console+file"            # console, file, or console+file
//! rotation = "daily"                  # daily, hourly, minutely, never
//! ```
//!
//! Or via environment variables:
//!
//! ```bash
//! MCP_LOGGING_LEVEL=debug cargo run
//! MCP_LOGGING_TARGETS=console cargo run
//! MCP_LOGGING_ROTATION=hourly cargo run
//! ```
//!
//! Runtime log level control:
//!
//! ```bash
//! RUST_LOG=debug cargo run                    # All modules at debug
//! RUST_LOG=my_crate=trace,tokio=info cargo run  # Per-module levels
//! ```

use crate::{Result, TemplateError, config::LoggingConfig};
use std::io;
use tracing_appender::{
    non_blocking::{NonBlocking, WorkerGuard},
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{
    Registry, filter::EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt,
};

/// Initialize the logging system with the provided configuration.
///
/// This function sets up the tracing subscriber with:
/// - File rotation based on `config.rotation` (daily, hourly, minutely, never)
/// - Non-blocking file writes to prevent I/O latency
/// - Multi-target output based on `config.targets` (console, file, or both)
/// - Log level filtering from `config.level`
/// - Runtime control via `RUST_LOG` environment variable
///
/// # Arguments
///
/// * `config` - Logging configuration loaded from TOML or environment variables
///
/// # Returns
///
/// Returns `Ok(WorkerGuard)` on success. The `WorkerGuard` **MUST** be stored in a named
/// variable (not `_`) to ensure buffered logs are flushed before program termination.
///
/// # Errors
///
/// Returns [`TemplateError::Logging`] if:
/// - Invalid rotation strategy specified (must be: daily, hourly, minutely, never)
/// - Invalid log level specified (must be: trace, debug, info, warn, error)
/// - Invalid targets specified (must be: console, file, console+file)
/// - Log file path cannot be parsed (missing directory or filename)
/// - Log directory cannot be created (permission denied)
/// - File appender cannot be created
///
/// Returns [`TemplateError::Io`] for file system errors.
///
/// # Examples
///
/// ```no_run
/// use rmcp_starter_template::{Config, logging};
///
/// fn main() -> rmcp_starter_template::Result<()> {
///     let config = Config::load()?;
///
///     // IMPORTANT: Store guard in named variable!
///     let _guard = logging::init_logging(&config.logging)?;
///
///     tracing::info!("Logging initialized successfully");
///
///     Ok(())
/// }
/// ```
///
/// ## With Error Handling
///
/// ```no_run
/// use rmcp_starter_template::{Config, logging};
///
/// # fn main() {
/// let config = Config::load().expect("Failed to load config");
///
/// let _guard = match logging::init_logging(&config.logging) {
///     Ok(guard) => guard,
///     Err(e) => {
///         eprintln!("Failed to initialize logging: {}", e);
///         std::process::exit(1);
///     }
/// };
///
/// tracing::info!("Application ready");
/// # }
/// ```
pub fn init_logging(config: &LoggingConfig) -> Result<WorkerGuard> {
    // Parse rotation strategy from config
    let rotation = parse_rotation(&config.rotation)?;

    // Parse log level for EnvFilter
    let env_filter = parse_log_level(&config.level)?;

    // Extract directory and filename from config path
    let (log_dir, log_filename) = parse_log_path(&config.file)?;

    // Create log directory if it doesn't exist
    std::fs::create_dir_all(&log_dir).map_err(|e| TemplateError::Logging {
        message: format!(
            "Failed to create log directory '{}': {}",
            log_dir.display(),
            e
        ),
    })?;

    // Create rolling file appender
    let file_appender = RollingFileAppender::new(rotation, &log_dir, &log_filename);

    // Wrap with non-blocking writer for async I/O
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Build subscriber based on targets configuration
    match config.targets.as_str() {
        "console" => {
            init_console_only(env_filter)?;
        }
        "file" => {
            init_file_only(non_blocking, env_filter)?;
        }
        "console+file" => {
            init_console_and_file(non_blocking, env_filter)?;
        }
        _ => {
            return Err(TemplateError::Logging {
                message: format!(
                    "Invalid targets '{}': must be 'console', 'file', or 'console+file'",
                    config.targets
                ),
            });
        }
    }

    Ok(guard)
}

/// Parse rotation strategy string into Rotation enum.
///
/// # Arguments
///
/// * `rotation` - Rotation strategy string from config ("daily", "hourly", "minutely", "never")
///
/// # Returns
///
/// Returns `Ok(Rotation)` for valid values, `Err(TemplateError::Logging)` for invalid values.
fn parse_rotation(rotation: &str) -> Result<Rotation> {
    match rotation {
        "minutely" => Ok(Rotation::MINUTELY),
        "hourly" => Ok(Rotation::HOURLY),
        "daily" => Ok(Rotation::DAILY),
        "never" => Ok(Rotation::NEVER),
        _ => Err(TemplateError::Logging {
            message: format!(
                "Invalid rotation strategy '{}': must be 'daily', 'hourly', 'minutely', or 'never'",
                rotation
            ),
        }),
    }
}

/// Parse log level string into EnvFilter.
///
/// # Arguments
///
/// * `level` - Log level string from config ("trace", "debug", "info", "warn", "error")
///
/// # Returns
///
/// Returns `Ok(EnvFilter)` on success, `Err(TemplateError::Logging)` if parsing fails.
///
/// # Notes
///
/// The returned EnvFilter will also respect the `RUST_LOG` environment variable if set,
/// allowing runtime log level control without recompilation.
fn parse_log_level(level: &str) -> Result<EnvFilter> {
    // Try to parse from RUST_LOG env var first, fall back to config level
    EnvFilter::try_from_default_env()
        .or_else(|_| {
            EnvFilter::try_new(level).map_err(|e| TemplateError::Logging {
                message: format!("Invalid log level '{}': {}", level, e),
            })
        })
        .map_err(|e| TemplateError::Logging {
            message: format!("Failed to create log filter: {}", e),
        })
}

/// Parse log file path into directory and filename components.
///
/// # Arguments
///
/// * `path` - Log file path from config
///
/// # Returns
///
/// Returns `Ok((directory, filename))` on success, `Err(TemplateError::Logging)` if path
/// cannot be parsed (missing parent directory or filename).
fn parse_log_path(path: &std::path::Path) -> Result<(std::path::PathBuf, String)> {
    let log_dir = path
        .parent()
        .ok_or_else(|| TemplateError::Logging {
            message: format!("Log file path has no parent directory: {}", path.display()),
        })?
        .to_path_buf();

    let log_filename = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| TemplateError::Logging {
            message: format!("Log file path has no filename: {}", path.display()),
        })?
        .to_string();

    Ok((log_dir, log_filename))
}

/// Initialize subscriber with console output only.
fn init_console_only(env_filter: EnvFilter) -> Result<()> {
    let console_layer = fmt::layer()
        .pretty()
        .with_target(true)
        .with_level(true)
        .with_thread_ids(false)
        .with_writer(io::stdout);

    Registry::default()
        .with(console_layer)
        .with(env_filter)
        .init();

    Ok(())
}

/// Initialize subscriber with file output only.
fn init_file_only(non_blocking: NonBlocking, env_filter: EnvFilter) -> Result<()> {
    let file_layer = fmt::layer()
        .compact()
        .with_target(true)
        .with_level(true)
        .with_thread_ids(true)
        .with_ansi(false) // No color codes in files
        .with_writer(non_blocking);

    Registry::default().with(file_layer).with(env_filter).init();

    Ok(())
}

/// Initialize subscriber with both console and file output.
fn init_console_and_file(non_blocking: NonBlocking, env_filter: EnvFilter) -> Result<()> {
    let console_layer = fmt::layer()
        .pretty()
        .with_target(true)
        .with_level(true)
        .with_thread_ids(false)
        .with_writer(io::stdout);

    let file_layer = fmt::layer()
        .compact()
        .with_target(true)
        .with_level(true)
        .with_thread_ids(true)
        .with_ansi(false) // No color codes in files
        .with_writer(non_blocking);

    Registry::default()
        .with(console_layer)
        .with(file_layer)
        .with(env_filter)
        .init();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LoggingConfig;
    use std::path::PathBuf;

    #[test]
    fn test_parse_rotation_valid() {
        assert!(matches!(parse_rotation("minutely"), Ok(Rotation::MINUTELY)));
        assert!(matches!(parse_rotation("hourly"), Ok(Rotation::HOURLY)));
        assert!(matches!(parse_rotation("daily"), Ok(Rotation::DAILY)));
        assert!(matches!(parse_rotation("never"), Ok(Rotation::NEVER)));
    }

    #[test]
    fn test_parse_rotation_invalid() {
        let result = parse_rotation("weekly");
        assert!(result.is_err());
        match result {
            Err(TemplateError::Logging { message }) => {
                assert!(message.contains("Invalid rotation strategy"));
                assert!(message.contains("weekly"));
            }
            _ => panic!("Expected Logging error"),
        }
    }

    #[test]
    fn test_parse_log_level_valid() {
        // Note: This test may be affected by RUST_LOG env var
        let result = parse_log_level("info");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_log_level_accepts_all_levels() {
        // EnvFilter accepts standard log levels
        assert!(parse_log_level("trace").is_ok());
        assert!(parse_log_level("debug").is_ok());
        assert!(parse_log_level("info").is_ok());
        assert!(parse_log_level("warn").is_ok());
        assert!(parse_log_level("error").is_ok());
    }

    #[test]
    fn test_parse_log_level_accepts_target_directives() {
        // EnvFilter is intentionally permissive and accepts target directives
        // like "my_crate=debug" or even arbitrary target names
        // This is by design for flexible filtering
        assert!(parse_log_level("my_crate=debug").is_ok());
        assert!(parse_log_level("some_module").is_ok());
    }

    #[test]
    fn test_parse_log_path_valid() {
        let path = PathBuf::from("logs/mcp-server.log");
        let result = parse_log_path(&path);
        assert!(result.is_ok());

        let (dir, filename) = result.unwrap();
        assert_eq!(dir, PathBuf::from("logs"));
        assert_eq!(filename, "mcp-server");
    }

    #[test]
    fn test_parse_log_path_absolute() {
        let path = PathBuf::from("/var/log/mcp-server.log");
        let result = parse_log_path(&path);
        assert!(result.is_ok());

        let (dir, filename) = result.unwrap();
        assert_eq!(dir, PathBuf::from("/var/log"));
        assert_eq!(filename, "mcp-server");
    }

    #[test]
    fn test_parse_log_path_no_parent() {
        let path = PathBuf::from("mcp-server.log");
        let result = parse_log_path(&path);
        // Current directory "." is a valid parent
        assert!(result.is_ok());
    }

    #[test]
    fn test_logging_config_defaults() {
        let config = LoggingConfig::default();
        assert_eq!(config.level, "info");
        assert_eq!(config.file, PathBuf::from("logs/mcp-server.log"));
        assert_eq!(config.targets, "console+file");
        assert_eq!(config.rotation, "daily");
    }

    // Note: Cannot easily test init_logging() because it sets global subscriber
    // and can only be called once per process. Integration tests would require
    // separate test binaries.
}
