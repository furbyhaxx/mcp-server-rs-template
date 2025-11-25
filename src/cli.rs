//! Command-line interface for the rmcp-starter-template.
//!
//! This module provides CLI argument parsing using clap's derive API. The CLI
//! supports multiple subcommands with the primary one being `serve` for starting
//! the MCP server.
//!
//! # Examples
//!
//! ## Running with Default Transport (Stdio)
//!
//! ```bash
//! cargo run -- serve
//! ```
//!
//! ## Specifying Transport Explicitly
//!
//! ```bash
//! cargo run -- serve --transport stdio
//! cargo run -- serve -T http
//! ```
//!
//! ## Getting Help
//!
//! ```bash
//! cargo run -- --help
//! cargo run -- serve --help
//! ```
//!
//! # Architecture
//!
//! The CLI is structured with:
//! - [`Cli`]: Top-level parser with version and metadata
//! - [`Commands`]: Subcommand routing enum
//! - [`ServeArgs`]: Arguments for the serve subcommand
//! - [`Transport`]: Transport protocol selection

use clap::{Parser, Subcommand, ValueEnum};

/// Command-line interface for the MCP server.
///
/// This is the top-level CLI structure. Use `Cli::parse()` to parse
/// command-line arguments.
///
/// # Examples
///
/// ```no_run
/// use rmcp_starter_template::cli::Cli;
/// use clap::Parser;
///
/// # fn main() {
/// let cli = Cli::parse();
/// // Process commands...
/// # }
/// ```
#[derive(Parser, Debug)]
#[command(
    name = "mcp-server",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = env!("CARGO_PKG_DESCRIPTION"),
    long_about = "A production-ready Rust MCP server starter template with support for \
                  stdio and HTTP transports, layered configuration, and structured logging."
)]
pub struct Cli {
    /// The subcommand to execute
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands for the MCP server.
///
/// Currently supports:
/// - `serve`: Start the MCP server with specified transport
///
/// More subcommands may be added in future versions (e.g., `status`, `stop`).
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start the MCP server
    ///
    /// Initializes and runs the MCP server with the specified transport protocol.
    /// Configuration is loaded from TOML files and environment variables.
    Serve(ServeArgs),
}

/// Arguments for the serve subcommand.
///
/// Controls how the MCP server communicates with clients via transport selection.
///
/// # Examples
///
/// ```bash
/// # Use transport from config (TOML or environment variables)
/// mcp-server serve
///
/// # Explicitly specify transport (overrides config)
/// mcp-server serve --transport stdio
/// mcp-server serve -T http
/// ```
#[derive(Parser, Debug)]
pub struct ServeArgs {
    /// Transport protocol for client communication
    ///
    /// - `stdio`: Standard input/output - suitable for local process communication
    /// - `http`: HTTP with Server-Sent Events - suitable for network clients
    ///
    /// If not specified, uses value from config/default.toml or MCP_TRANSPORT_DEFAULT
    /// environment variable (defaults to stdio if neither is set).
    ///
    /// Transport configuration (ports, buffer sizes) is controlled via
    /// config/default.toml or MCP_TRANSPORT_* environment variables.
    #[arg(
        short = 'T',
        long = "transport",
        value_enum,
        help = "Transport protocol (overrides config if specified)"
    )]
    pub transport: Option<Transport>,
}

/// Transport protocol selection.
///
/// Defines the communication mechanism between the MCP server and clients.
///
/// # Mapping to Configuration
///
/// These enum variants correspond to the `transport.default` configuration value:
/// - `Transport::Stdio` → `"stdio"`
/// - `Transport::Http` → `"http"`
///
/// Use [`Transport::as_str()`] to get the configuration string representation.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Transport {
    /// Standard input/output transport
    ///
    /// Uses stdin for receiving requests and stdout for sending responses.
    /// Suitable for local process communication and Claude Desktop integration.
    Stdio,

    /// HTTP transport with Server-Sent Events
    ///
    /// Runs an HTTP server that clients can connect to over the network.
    /// Configuration: See `config.transport.http` settings.
    Http,
}

impl Transport {
    /// Convert the transport to its configuration string representation.
    ///
    /// Returns the string value used in configuration files and the
    /// `transport.default` field.
    ///
    /// # Examples
    ///
    /// ```
    /// use rmcp_starter_template::cli::Transport;
    ///
    /// assert_eq!(Transport::Stdio.as_str(), "stdio");
    /// assert_eq!(Transport::Http.as_str(), "http");
    /// ```
    pub fn as_str(&self) -> &str {
        match self {
            Transport::Stdio => "stdio",
            Transport::Http => "http",
        }
    }
}

impl std::fmt::Display for Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli_config() {
        // This test verifies that the CLI configuration is valid
        // and will catch errors at compile time
        Cli::command().debug_assert();
    }

    #[test]
    fn test_transport_as_str() {
        assert_eq!(Transport::Stdio.as_str(), "stdio");
        assert_eq!(Transport::Http.as_str(), "http");
    }

    #[test]
    fn test_transport_display() {
        assert_eq!(format!("{}", Transport::Stdio), "stdio");
        assert_eq!(format!("{}", Transport::Http), "http");
    }

    #[test]
    fn test_cli_derives() {
        // Verify Debug is implemented
        let cli = Cli {
            command: Commands::Serve(ServeArgs {
                transport: Some(Transport::Stdio),
            }),
        };
        let debug_str = format!("{:?}", cli);
        assert!(debug_str.contains("Cli"));
        assert!(debug_str.contains("Serve"));
    }

    #[test]
    fn test_transport_clone_copy() {
        let t1 = Transport::Stdio;
        let t2 = t1; // Copy
        // Clone is available but clippy warns against using .clone() on Copy types
        // Just verify Copy works (Clone is derived alongside Copy)

        assert_eq!(t1.as_str(), t2.as_str());
    }
}
