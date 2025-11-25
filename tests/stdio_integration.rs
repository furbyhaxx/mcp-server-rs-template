//! Integration tests for the MCP server stdio transport.
//!
//! This is the entry point for the stdio integration test suite.
//! Tests are organized into submodules by feature area.

// Common test utilities and server spawning
#[path = "stdio_integration/common.rs"]
mod common;

// Test submodules - organized by step
#[path = "stdio_integration/calculator_tests.rs"]
mod calculator_tests;
#[path = "stdio_integration/echo_tests.rs"]
mod echo_tests;
#[path = "stdio_integration/error_tests.rs"]
mod error_tests;
#[path = "stdio_integration/harness_tests.rs"]
mod harness_tests;
#[path = "stdio_integration/resource_prompt_tests.rs"]
mod resource_prompt_tests;
