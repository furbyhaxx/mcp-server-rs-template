//! Configuration management for the rmcp-starter-template.
//!
//! This module provides hierarchical configuration loading with support for:
//! - TOML configuration files
//! - Environment variable overrides (prefix: `MCP_`)
//! - Type-safe configuration structs with serde
//!
//! # Configuration Hierarchy
//!
//! Configuration sources are merged in the following order (later sources override earlier):
//!
//! 1. `config/default.toml` - Default configuration file
//! 2. Environment variables - Variables prefixed with `MCP_`
//!
//! # Environment Variable Mapping
//!
//! Environment variables are automatically mapped to nested configuration using underscore
//! separation. For example:
//!
//! - `MCP_SERVER_NAME` → `config.server.name`
//! - `MCP_LOGGING_LEVEL` → `config.logging.level`
//! - `MCP_TRANSPORT_HTTP_PORT` → `config.transport.http.port`
//!
//! # Examples
//!
//! ## Loading Configuration
//!
//! ```no_run
//! use rmcp_starter_template::config::Config;
//!
//! fn main() -> rmcp_starter_template::Result<()> {
//!     // Load configuration from file and environment
//!     let config = Config::load()?;
//!
//!     println!("Server: {} v{}", config.server.name, config.server.version);
//!     println!("Log level: {}", config.logging.level);
//!     println!("Transport: {}", config.transport.default);
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Overriding with Environment Variables
//!
//! ```bash
//! # Override log level
//! MCP_LOGGING_LEVEL=debug cargo run
//!
//! # Override HTTP port
//! MCP_TRANSPORT_HTTP_PORT=8080 cargo run
//!
//! # Override multiple values
//! MCP_SERVER_NAME="my-server" MCP_LOGGING_LEVEL=trace cargo run
//! ```
//!
//! ## Configuration File Structure
//!
//! The configuration file (`config/default.toml`) follows this structure:
//!
//! ```toml
//! [server]
//! name = "rmcp-starter-template"
//! version = "0.1.0"
//!
//! [logging]
//! level = "info"
//! file = "logs/mcp-server.log"
//! targets = "console+file"
//! rotation = "daily"
//!
//! [transport]
//! default = "stdio"
//!
//! [transport.http]
//! host = "0.0.0.0"
//! port = 3000
//! max_connections = 100
//! timeout_secs = 30
//!
//! [transport.stdio]
//! buffer_size = 8192
//! ```

use crate::Result;
use figment::{
    Figment,
    providers::{Env, Format, Toml},
};
use serde::Deserialize;
use std::path::PathBuf;

/// Main configuration structure for the MCP server.
///
/// This struct contains all configuration sections: server metadata, logging settings,
/// and transport configuration. It is loaded from TOML files and environment variables
/// using the [`Config::load()`] method.
///
/// # Examples
///
/// ```no_run
/// use rmcp_starter_template::config::Config;
///
/// let config = Config::load()?;
/// println!("Server: {}", config.server.name);
/// # Ok::<(), rmcp_starter_template::TemplateError>(())
/// ```
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// Server identification and metadata
    #[serde(default)]
    pub server: ServerConfig,

    /// Logging configuration (level, file, targets)
    #[serde(default)]
    pub logging: LoggingConfig,

    /// Transport configuration (stdio, HTTP)
    #[serde(default)]
    pub transport: TransportConfig,
}

impl Config {
    /// Load configuration from TOML file and environment variables.
    ///
    /// Configuration is loaded with the following precedence (later overrides earlier):
    /// 1. `config/default.toml` - Default configuration
    /// 2. Environment variables with `MCP_` prefix
    ///
    /// # Errors
    ///
    /// Returns [`crate::TemplateError::Config`] if:
    /// - Configuration file is missing or has invalid TOML syntax
    /// - Environment variables have invalid values or types
    /// - Required configuration fields are missing
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use rmcp_starter_template::config::Config;
    ///
    /// // Load with defaults from file
    /// let config = Config::load()?;
    /// println!("Loaded config for {}", config.server.name);
    /// # Ok::<(), rmcp_starter_template::TemplateError>(())
    /// ```
    pub fn load() -> Result<Self> {
        let config: Config = Figment::new()
            .merge(Toml::file("config/default.toml"))
            .merge(Env::prefixed("MCP_").split("_"))
            .extract()?;

        Ok(config)
    }
}

/// Server identification and metadata configuration.
///
/// Contains basic information about the server instance, such as its name and version.
/// These values are typically used for logging and protocol identification.
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    /// Server name identifier
    ///
    /// Default: `"rmcp-starter-template"`
    ///
    /// Override via: `MCP_SERVER_NAME`
    #[serde(default = "default_server_name")]
    pub name: String,

    /// Server version string
    ///
    /// Default: `"0.1.0"`
    ///
    /// Override via: `MCP_SERVER_VERSION`
    #[serde(default = "default_server_version")]
    pub version: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            name: default_server_name(),
            version: default_server_version(),
        }
    }
}

fn default_server_name() -> String {
    "rmcp-starter-template".to_string()
}

fn default_server_version() -> String {
    "0.1.0".to_string()
}

/// Logging system configuration.
///
/// Controls how and where the server writes log messages, including log level,
/// file output, and rotation settings.
#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    /// Log level filter
    ///
    /// Valid values: `"trace"`, `"debug"`, `"info"`, `"warn"`, `"error"`
    ///
    /// Default: `"info"`
    ///
    /// Override via: `MCP_LOGGING_LEVEL`
    #[serde(default = "default_log_level")]
    pub level: String,

    /// Path to log file
    ///
    /// Can be relative (to current directory) or absolute path.
    ///
    /// Default: `"logs/mcp-server.log"`
    ///
    /// Override via: `MCP_LOGGING_FILE`
    #[serde(default = "default_log_file")]
    pub file: PathBuf,

    /// Log output targets
    ///
    /// Valid values: `"console"`, `"file"`, `"console+file"`
    ///
    /// Default: `"console+file"`
    ///
    /// Override via: `MCP_LOGGING_TARGETS`
    #[serde(default = "default_log_targets")]
    pub targets: String,

    /// Log file rotation strategy
    ///
    /// Valid values: `"daily"`, `"hourly"`, `"minutely"`, `"never"`
    ///
    /// Default: `"daily"`
    ///
    /// Override via: `MCP_LOGGING_ROTATION`
    #[serde(default = "default_log_rotation")]
    pub rotation: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            file: default_log_file(),
            targets: default_log_targets(),
            rotation: default_log_rotation(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_log_file() -> PathBuf {
    PathBuf::from("logs/mcp-server.log")
}

fn default_log_targets() -> String {
    "console+file".to_string()
}

fn default_log_rotation() -> String {
    "daily".to_string()
}

/// Transport layer configuration.
///
/// Configures how the server communicates with clients, supporting both
/// stdio (standard input/output) and HTTP transports.
#[derive(Debug, Clone, Deserialize)]
pub struct TransportConfig {
    /// Default transport to use
    ///
    /// Valid values: `"stdio"`, `"http"`
    ///
    /// Default: `"stdio"`
    ///
    /// Override via: `MCP_TRANSPORT_DEFAULT`
    #[serde(default = "default_transport")]
    pub default: String,

    /// HTTP transport configuration
    #[serde(default)]
    pub http: HttpConfig,

    /// Stdio transport configuration
    #[serde(default)]
    pub stdio: StdioConfig,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            default: default_transport(),
            http: HttpConfig::default(),
            stdio: StdioConfig::default(),
        }
    }
}

fn default_transport() -> String {
    "stdio".to_string()
}

/// HTTP transport-specific configuration.
///
/// Settings for when the server uses HTTP/SSE transport for communication.
#[derive(Debug, Clone, Deserialize)]
pub struct HttpConfig {
    /// Host address to bind to
    ///
    /// Use `"0.0.0.0"` for all interfaces, `"127.0.0.1"` for localhost only.
    ///
    /// Default: `"0.0.0.0"`
    ///
    /// Override via: `MCP_TRANSPORT_HTTP_HOST`
    #[serde(default = "default_http_host")]
    pub host: String,

    /// Port to listen on
    ///
    /// Default: `3000`
    ///
    /// Override via: `MCP_TRANSPORT_HTTP_PORT`
    #[serde(default = "default_http_port")]
    pub port: u16,

    /// Maximum concurrent connections
    ///
    /// Default: `100`
    ///
    /// Override via: `MCP_TRANSPORT_HTTP_MAX_CONNECTIONS`
    #[serde(default = "default_http_max_connections")]
    pub max_connections: usize,

    /// Request timeout in seconds
    ///
    /// Default: `30`
    ///
    /// Override via: `MCP_TRANSPORT_HTTP_TIMEOUT_SECS`
    #[serde(default = "default_http_timeout_secs")]
    pub timeout_secs: u64,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            host: default_http_host(),
            port: default_http_port(),
            max_connections: default_http_max_connections(),
            timeout_secs: default_http_timeout_secs(),
        }
    }
}

fn default_http_host() -> String {
    "0.0.0.0".to_string()
}

fn default_http_port() -> u16 {
    3000
}

fn default_http_max_connections() -> usize {
    100
}

fn default_http_timeout_secs() -> u64 {
    30
}

/// Stdio transport-specific configuration.
///
/// Settings for when the server uses standard input/output for communication.
#[derive(Debug, Clone, Deserialize)]
pub struct StdioConfig {
    /// Buffer size for stdio operations (in bytes)
    ///
    /// Default: `8192`
    ///
    /// Override via: `MCP_TRANSPORT_STDIO_BUFFER_SIZE`
    #[serde(default = "default_stdio_buffer_size")]
    pub buffer_size: usize,
}

impl Default for StdioConfig {
    fn default() -> Self {
        Self {
            buffer_size: default_stdio_buffer_size(),
        }
    }
}

fn default_stdio_buffer_size() -> usize {
    8192
}

#[cfg(test)]
mod tests;
