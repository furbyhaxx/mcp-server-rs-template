//! MCP resource data structures and types for the rmcp-starter-template.
//!
//! This module provides data structures used by the MCP resources
//! implemented in the service module.
//!
//! # MCP Resources Overview
//!
//! Resources in MCP provide read-only data access, similar to GET endpoints
//! in a REST API. Unlike tools which perform actions, resources expose
//! data that AI assistants can query and use for context.
//!
//! # Implemented Resources
//!
//! - **server://info** - Server metadata including name, version, uptime, and capabilities

use serde::{Deserialize, Serialize};

/// Resource URI constants for this MCP server.
///
/// These URIs follow the custom scheme pattern `server://` to indicate
/// they are internal server resources rather than external files or URLs.
pub mod uris {
    /// URI for the server information resource.
    ///
    /// This resource provides metadata about the running server instance.
    pub const SERVER_INFO: &str = "server://info";
}

/// Server information returned by the server://info resource.
///
/// This structure contains metadata about the running MCP server instance,
/// useful for debugging, monitoring, and identification purposes.
///
/// # Example
///
/// ```rust
/// use rmcp_starter_template::service::resources::ServerInfoData;
///
/// let info = ServerInfoData {
///     name: "my-server".to_string(),
///     version: "1.0.0".to_string(),
///     uptime_seconds: 3600,
///     transport: "stdio".to_string(),
///     capabilities: vec!["tools".to_string(), "resources".to_string()],
/// };
///
/// let json = serde_json::to_string_pretty(&info).unwrap();
/// println!("{}", json);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfoData {
    /// The name of the MCP server.
    pub name: String,

    /// The version of the MCP server.
    pub version: String,

    /// How long the server has been running, in seconds.
    pub uptime_seconds: u64,

    /// The transport mechanism currently in use (e.g., "stdio", "http").
    pub transport: String,

    /// List of enabled capabilities (e.g., ["tools", "resources", "prompts"]).
    pub capabilities: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_info_data_serialization() {
        let info = ServerInfoData {
            name: "test-server".to_string(),
            version: "0.1.0".to_string(),
            uptime_seconds: 120,
            transport: "stdio".to_string(),
            capabilities: vec!["tools".to_string(), "resources".to_string()],
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"name\":\"test-server\""));
        assert!(json.contains("\"version\":\"0.1.0\""));
        assert!(json.contains("\"uptime_seconds\":120"));
        assert!(json.contains("\"transport\":\"stdio\""));
        assert!(json.contains("\"capabilities\":[\"tools\",\"resources\"]"));
    }

    #[test]
    fn test_server_info_data_deserialization() {
        let json = r#"{
            "name": "test-server",
            "version": "0.1.0",
            "uptime_seconds": 60,
            "transport": "http",
            "capabilities": ["tools"]
        }"#;

        let info: ServerInfoData = serde_json::from_str(json).unwrap();
        assert_eq!(info.name, "test-server");
        assert_eq!(info.version, "0.1.0");
        assert_eq!(info.uptime_seconds, 60);
        assert_eq!(info.transport, "http");
        assert_eq!(info.capabilities, vec!["tools"]);
    }

    #[test]
    fn test_server_info_uris() {
        assert_eq!(uris::SERVER_INFO, "server://info");
    }
}
