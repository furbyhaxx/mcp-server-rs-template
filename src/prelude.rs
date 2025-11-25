//! Prelude module for the rmcp-starter-template.
//!
//! This module re-exports the most commonly used types and traits from the library,
//! providing a convenient import path for users. It follows the Rust convention
//! of prelude modules that import the essential API surface.
//!
//! # Usage
//!
//! Import the prelude to get access to the most common types:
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
//!
//! # Re-exports
//!
//! - **Configuration**: [`Config`] for loading configuration
//! - **Error Handling**: [`Result`], [`TemplateError`] for error handling
//! - **Logging**: [`init_logging`] for setting up logging
//! - **Service**: [`TemplateService`] for MCP service implementation
//! - **Transport**: [`Transport`] enum for transport selection
//! - **CLI**: [`Cli`] for command-line parsing

// Re-export core types
pub use crate::config::Config;
pub use crate::error::{Result, TemplateError};
pub use crate::logging::init_logging;
pub use crate::service::TemplateService;
pub use crate::transport::Transport;

// Re-export service submodules for convenience
pub use crate::service::prompts;
pub use crate::service::resources;
pub use crate::service::tools;

// Re-export CLI types
pub use crate::cli::{Cli, Commands, ServeArgs};

// Re-export external dependencies that are commonly used
pub use clap::Parser;
pub use tracing::{debug, error, info, trace, warn};
