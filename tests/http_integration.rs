//! HTTP integration tests for the MCP server.
//!
//! These tests spawn the actual MCP server binary with HTTP transport,
//! connect to it via SSE client, and test all MCP capabilities.
//!
//! # Test Organization
//!
//! - `common`: Shared test utilities and server management
//! - `echo_tests`: Tests for the echo tool
//! - `calculator_tests`: Tests for calculator and counter tools
//! - `error_tests`: Tests for error handling and edge cases
//!
//! # Running Tests
//!
//! ```bash
//! cargo test --test http_integration
//! ```
//!
//! Note: These tests spawn actual server processes and use real HTTP
//! connections. They may take longer than unit tests and require
//! network resources.

#[path = "http_integration/common.rs"]
mod common;

#[path = "http_integration/echo_tests.rs"]
mod echo_tests;

#[path = "http_integration/calculator_tests.rs"]
mod calculator_tests;

#[path = "http_integration/error_tests.rs"]
mod error_tests;
