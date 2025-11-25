//! # Rust MCP Server Starter Template
//!
//! A production-ready, well-documented starter template for building MCP (Model Context Protocol) servers in Rust.
//!
//! This template provides:
//! - CLI with serve subcommand using clap
//! - Layered configuration (TOML → Env → CLI) using figment
//! - Production-ready logging with file rotation using tracing
//! - Support for stdio and HTTP transports
//! - Example implementations of tools, resources, and prompts
//!
//! ## Quick Start
//!
//! Run the server with stdio transport:
//! ```bash
//! cargo run -- serve --transport stdio
//! ```
//!
//! ## Configuration
//!
//! Load configuration from files and environment variables:
//!
//! ```no_run
//! use rmcp_starter_template::config::Config;
//!
//! fn main() -> rmcp_starter_template::Result<()> {
//!     let config = Config::load()?;
//!     println!("Server: {}", config.server.name);
//!     Ok(())
//! }
//! ```
//!
//! Override configuration with environment variables:
//!
//! ```bash
//! MCP_LOGGING_LEVEL=debug cargo run
//! MCP_TRANSPORT_HTTP_PORT=8080 cargo run
//! ```
//!
//! ## CLI Parsing
//!
//! Parse command-line arguments with clap:
//!
//! ```no_run
//! use rmcp_starter_template::cli::Cli;
//! use clap::Parser;
//!
//! # fn main() {
//! let cli = Cli::parse();
//! // Process commands
//! # }
//! ```
//!
//! ## Logging
//!
//! Initialize production-ready logging:
//!
//! ```no_run
//! use rmcp_starter_template::{Config, logging};
//!
//! fn main() -> rmcp_starter_template::Result<()> {
//!     let config = Config::load()?;
//!
//!     // Initialize logging - must store guard!
//!     let _guard = logging::init_logging(&config.logging)?;
//!
//!     tracing::info!("Application started");
//!     Ok(())
//! }
//! ```
//!
//! ## Error Handling
//!
//! All errors in this library are consolidated into [`TemplateError`].
//! Use the [`Result`] type alias for function returns:
//!
//! ```
//! use rmcp_starter_template::Result;
//!
//! fn my_function() -> Result<()> {
//!     // Your code here
//!     Ok(())
//! }
//! ```
//!
//! ## Prelude
//!
//! For convenience, import the prelude to get access to the most common types:
//!
//! ```no_run
//! use rmcp_starter_template::prelude::*;
//!
//! fn main() -> Result<()> {
//!     let config = Config::load()?;
//!     let _guard = init_logging(&config.logging)?;
//!
//!     tracing::info!("Server started");
//!     Ok(())
//! }
//! ```

pub mod cli;
pub mod config;
pub mod error;
pub mod logging;
pub mod prelude;
pub mod service;
pub mod transport;

pub use config::Config;
pub use error::{Result, TemplateError};

// Re-export commonly used types from service module
pub use service::TemplateService;
pub use service::prompts;
pub use service::resources;
