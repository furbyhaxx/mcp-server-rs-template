//! Unit tests for the configuration module.
//!
//! These tests verify:
//! - Loading configuration from TOML files (Step 7.1.1.1)
//! - Environment variable overrides (Step 7.1.1.2)
//! - Error handling for invalid configuration (Step 7.1.1.3)

use super::*;
use figment::{Figment, providers::Data};
use std::sync::Mutex;

// Mutex to serialize environment variable tests (prevent parallel test interference)
static ENV_MUTEX: Mutex<()> = Mutex::new(());

// =============================================================================
// Step 7.1.1.1: Test loading from TOML file
// =============================================================================

#[test]
fn test_load_default_config() {
    // This test verifies loading from config/default.toml works
    // Lock mutex to prevent env var interference from parallel tests
    let _lock = ENV_MUTEX.lock().unwrap();

    let config = Config::load();
    assert!(
        config.is_ok(),
        "Failed to load default config: {:?}",
        config.err()
    );

    let config = config.unwrap();
    assert_eq!(config.server.name, "rmcp-starter-template");
    assert_eq!(config.logging.level, "info");
    assert_eq!(config.transport.default, "stdio");
}

#[test]
fn test_server_config_defaults() {
    let config = ServerConfig::default();
    assert_eq!(config.name, "rmcp-starter-template");
    assert_eq!(config.version, "0.1.0");
}

#[test]
fn test_logging_config_defaults() {
    let config = LoggingConfig::default();
    assert_eq!(config.level, "info");
    assert_eq!(config.file, PathBuf::from("logs/mcp-server.log"));
    assert_eq!(config.targets, "console+file");
    assert_eq!(config.rotation, "daily");
}

#[test]
fn test_transport_config_defaults() {
    let config = TransportConfig::default();
    assert_eq!(config.default, "stdio");
    assert_eq!(config.http.port, 3000);
    assert_eq!(config.http.host, "0.0.0.0");
    assert_eq!(config.stdio.buffer_size, 8192);
}

#[test]
fn test_http_config_defaults() {
    let http = HttpConfig::default();
    assert_eq!(http.host, "0.0.0.0");
    assert_eq!(http.port, 3000);
    assert_eq!(http.max_connections, 100);
    assert_eq!(http.timeout_secs, 30);
}

#[test]
fn test_stdio_config_defaults() {
    let stdio = StdioConfig::default();
    assert_eq!(stdio.buffer_size, 8192);
}

#[test]
fn test_config_is_cloneable() {
    // Verify Config can be cloned (needed for passing to multiple modules)
    let config = Config::load().expect("Failed to load config");
    let cloned = config.clone();

    assert_eq!(config.server.name, cloned.server.name);
    assert_eq!(config.logging.level, cloned.logging.level);
}

#[test]
fn test_config_is_debuggable() {
    // Verify Config implements Debug (useful for logging)
    let config = Config::load().expect("Failed to load config");
    let debug_output = format!("{:?}", config);

    assert!(debug_output.contains("ServerConfig"));
    assert!(debug_output.contains("LoggingConfig"));
    assert!(debug_output.contains("TransportConfig"));
}

// =============================================================================
// Step 7.1.1.2: Test environment variable overrides
// =============================================================================

#[test]
fn test_env_var_override_server_name() {
    // Test that MCP_SERVER_NAME environment variable overrides config
    // Lock mutex to serialize env var access
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
        std::env::set_var("MCP_SERVER_NAME", "test-server");
    }

    let config = Config::load().expect("Failed to load config");
    assert_eq!(config.server.name, "test-server");

    // Cleanup
    unsafe {
        std::env::remove_var("MCP_SERVER_NAME");
    }
}

#[test]
fn test_env_var_override_nested_logging_level() {
    // Test that MCP_LOGGING_LEVEL maps to config.logging.level
    // Lock mutex to serialize env var access
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
        std::env::set_var("MCP_LOGGING_LEVEL", "debug");
    }

    let config = Config::load().expect("Failed to load config");
    assert_eq!(config.logging.level, "debug");

    // Cleanup
    unsafe {
        std::env::remove_var("MCP_LOGGING_LEVEL");
    }
}

#[test]
fn test_env_var_override_deeply_nested_http_port() {
    // Test that MCP_TRANSPORT_HTTP_PORT maps to config.transport.http.port
    // Lock mutex to serialize env var access
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
        std::env::set_var("MCP_TRANSPORT_HTTP_PORT", "8080");
    }

    let config = Config::load().expect("Failed to load config");
    assert_eq!(config.transport.http.port, 8080);

    // Cleanup
    unsafe {
        std::env::remove_var("MCP_TRANSPORT_HTTP_PORT");
    }
}

#[test]
fn test_env_var_multiple_overrides() {
    // Test multiple environment variable overrides at once
    // Lock mutex to serialize env var access
    let _lock = ENV_MUTEX.lock().unwrap();

    unsafe {
        std::env::set_var("MCP_SERVER_NAME", "multi-test");
        std::env::set_var("MCP_LOGGING_LEVEL", "trace");
        std::env::set_var("MCP_TRANSPORT_HTTP_PORT", "9000");
    }

    let config = Config::load().expect("Failed to load config");
    assert_eq!(config.server.name, "multi-test");
    assert_eq!(config.logging.level, "trace");
    assert_eq!(config.transport.http.port, 9000);

    // Cleanup
    unsafe {
        std::env::remove_var("MCP_SERVER_NAME");
        std::env::remove_var("MCP_LOGGING_LEVEL");
        std::env::remove_var("MCP_TRANSPORT_HTTP_PORT");
    }
}

// =============================================================================
// Step 7.1.1.3: Test error handling for invalid config
// =============================================================================
//
// These tests use Figment's Data provider to inject invalid configuration
// directly, avoiding environment variable manipulation that could cause
// test isolation issues when tests run in parallel across modules.
//
// Note: Environment variable overrides only work for fields WITHOUT underscores
// in their names. This is because Figment's Env::split("_") uses underscore as
// the separator for nested keys. Fields like `max_connections`, `timeout_secs`,
// and `buffer_size` cannot be overridden via env vars with the current setup.

#[test]
fn test_invalid_port_type_via_figment() {
    // Test that invalid type for port (u16) causes Figment to fail
    // Uses Figment Data provider instead of env vars for test isolation
    let invalid_port_toml = r#"
        [transport.http]
        port = "not_a_number"
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(invalid_port_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for non-numeric port, got {:?}",
        result.ok()
    );
}

#[test]
fn test_invalid_toml_syntax() {
    // Test that invalid TOML content causes Figment to fail
    // This tests the error path when TOML parsing fails
    let invalid_toml = r#"
        [server
        name = "broken"
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(invalid_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for invalid TOML syntax, got {:?}",
        result.ok()
    );
}

#[test]
fn test_config_loads_with_defaults_when_no_toml() {
    // Test that Config loads successfully with defaults even when using
    // an empty/missing TOML source (due to #[serde(default)] attributes)
    let empty_toml = "";

    let result = Figment::new()
        .merge(Data::<Toml>::string(empty_toml))
        .extract::<Config>();

    assert!(
        result.is_ok(),
        "Config should load with defaults, got error: {:?}",
        result.err()
    );

    let config = result.unwrap();
    // Verify defaults are applied
    assert_eq!(config.server.name, "rmcp-starter-template");
    assert_eq!(config.server.version, "0.1.0");
    assert_eq!(config.logging.level, "info");
    assert_eq!(config.transport.default, "stdio");
}

#[test]
fn test_invalid_port_out_of_range() {
    // Test that port value exceeding u16::MAX causes Figment to fail
    let port_too_large_toml = r#"
        [transport.http]
        port = 70000
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(port_too_large_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for port exceeding u16::MAX, got {:?}",
        result.ok()
    );
}

#[test]
fn test_invalid_max_connections_type() {
    // Test that invalid type for max_connections (usize) causes Figment to fail
    let invalid_toml = r#"
        [transport.http]
        max_connections = "many"
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(invalid_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for non-numeric max_connections, got {:?}",
        result.ok()
    );
}

#[test]
fn test_invalid_timeout_type() {
    // Test that invalid type for timeout_secs (u64) causes Figment to fail
    let invalid_toml = r#"
        [transport.http]
        timeout_secs = "forever"
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(invalid_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for non-numeric timeout_secs, got {:?}",
        result.ok()
    );
}

#[test]
fn test_invalid_buffer_size_type() {
    // Test that invalid type for buffer_size (usize) causes Figment to fail
    let invalid_toml = r#"
        [transport.stdio]
        buffer_size = "large"
    "#;

    let result = Figment::new()
        .merge(Data::<Toml>::string(invalid_toml))
        .extract::<Config>();

    assert!(
        result.is_err(),
        "Expected error for non-numeric buffer_size, got {:?}",
        result.ok()
    );
}

#[test]
fn test_figment_error_converts_to_template_error() {
    // Verify that figment::Error is properly converted to TemplateError::Config
    // Uses Figment Data provider to inject invalid config for test isolation
    use crate::TemplateError;

    let invalid_toml = r#"
        [transport.http]
        port = "invalid"
    "#;

    // Create a figment error via invalid extraction
    let figment_result = Figment::new()
        .merge(Data::<Toml>::string(invalid_toml))
        .extract::<Config>();

    // Convert figment::Error to TemplateError via From impl
    let template_result: crate::Result<Config> = figment_result.map_err(|e| e.into());

    let err = template_result.expect_err("Expected error");
    assert!(
        matches!(err, TemplateError::Config(_)),
        "Expected TemplateError::Config variant, got {:?}",
        err
    );
}
