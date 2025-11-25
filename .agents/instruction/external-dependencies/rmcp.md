# rmcp

**Version**: 0.8.5 | **Repository**: https://github.com/modelcontextprotocol/rust-sdk | **Docs**: https://docs.rs/rmcp/0.8.5/rmcp/

## Installation

```bash
cargo add rmcp -F server
```

Or add to `Cargo.toml`:

```toml
[dependencies]
rmcp = { version = "0.8.5", features = ["server"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
schemars = "1"
```

## Important Infos

**Critical Requirements:**
- **Rust Edition**: Requires Rust 2024 edition (Rust 1.85+)
- **Async Runtime**: tokio is required (`#[tokio::main]`)
- **Thread Safety**: Use `Arc<Mutex<T>>` for shared state across async tasks
- **Clone Requirement**: Structs with `#[tool_router]` MUST implement `Clone`
- **Transport**: Use `(stdin(), stdout())` for stdio transport (no built-in transport-io feature)

**Feature Flags Overview:**
- `server` - Server functionality and tool system (required)
- `client` - Client functionality for connecting to servers (optional)
- `macros` - Procedural macros (`#[tool]`, `#[tool_router]`, `#[prompt]`, etc.) (optional)

## Where to find more infos

- Official Docs: https://docs.rs/rmcp/0.8.5/rmcp/
- GitHub Repository: https://github.com/modelcontextprotocol/rust-sdk
- MCP Specification: https://modelcontextprotocol.io/
- Quick Start Examples: https://github.com/modelcontextprotocol/rust-sdk/tree/main/examples

## Quick Start

### Minimal Stdio Server

```rust
use rmcp::{
    ServerHandler,
    ServiceExt,
};
use tokio::io::{stdin, stdout};

#[derive(Clone)]
pub struct Counter {
    counter: std::sync::Arc<tokio::sync::Mutex<i32>>,
}

#[tool_router]
impl Counter {
    pub fn new() -> Self {
        Self {
            counter: std::sync::Arc::new(tokio::sync::Mutex::new(0)),
        }
    }

    #[tool(description = "Increment the counter by 1")]
    pub async fn increment(&self) -> Result<rmcp::CallToolResult, rmcp::ErrorData> {
        let mut counter = self.counter.lock().await;
        *counter += 1;
        Ok(rmcp::CallToolResult::success(vec![
            rmcp::Content::text(counter.to_string()),
        ]))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let counter = Counter::new();
    let transport = (stdin(), stdout());
    let service = counter.serve(transport).await?;
    service.waiting().await?;
    Ok(())
}
```

## Core Concepts

**MCP Protocol**: Model Context Protocol - allows AI assistants to communicate with external services exposing three capability types:

- **Tools**: Callable functions that perform actions (like POST endpoints)
- **Resources**: Read-only data access (like GET endpoints)
- **Prompts**: Template-based guidance messages for LLMs

**Key Architecture Components:**

- `ServerHandler` - Trait that servers implement to handle MCP requests
- `ServiceExt` - Extension trait providing `.serve()` method for transport initialization
- `Transport` - Abstraction for I/O mechanism (stdio, HTTP, SSE, child process)
- `Service` - Active MCP server instance handling client communication
- `Content` - Response content type wrapping text, images, or embedded resources
- `CallToolResult` - Structured result from tool execution (success or error)
- `Json<T>` - Wrapper enabling automatic JSON schema generation from Rust types

**Server Initialization Flow:**

1. Create struct implementing `Clone` with service state
2. Apply `#[tool_router]` macro to impl block
3. Define tool methods with `#[tool]` macro
4. Create transport using `(stdin(), stdout())` for stdio
5. Call `.serve(transport).await?` to initialize
6. Call `.waiting().await?` to block and handle requests

**Error Handling Strategy:**

- Return `Err(rmcp::ErrorData)` for tool execution failures
- Tool errors reported via `CallToolResult` (client can see and retry)
- Protocol errors returned as MCP error responses (invalid params, not found)
- Use standard JSON-RPC error codes (-32602 for invalid params, -32603 for internal)

**Async Patterns:**

- All tool methods MUST be `async fn`
- Use `tokio::sync::Mutex` for shared mutable state (not `std::sync::Mutex`)
- `Arc<Mutex<T>>` pattern for state accessible across cloned handlers
- Service handles concurrent tool calls automatically

## API Reference

### Core Macros

```rust
#[tool_router]
// Applied to impl block. Routes tool calls via service pattern.
// Automatically implements ServerHandler with tool discovery/execution.

#[tool(description = "string")]
// Applied to async methods in #[tool_router] impl block.
// Parameters must support Deserialize + JsonSchema.
// Returns Result<CallToolResult, ErrorData>.

#[prompt(description = "string")]
// Defines prompt template accessible to LLMs.
// Prompt methods return PromptMessage results.

#[tool_handler]
// Simplified version - implements ServerHandler for service structs.
// Use when you need custom ServerHandler behavior.
```

### Essential Types & Functions

```rust
// Server Setup
impl ServiceExt for T {
    async fn serve<TR: IntoTransport>(self, transport: TR) -> Result<Service>;
}

// Tool Execution
pub async fn increment(&self, param: Type) -> Result<CallToolResult, ErrorData>;

// Result Construction
CallToolResult::success(content: Vec<Content>) -> CallToolResult;
CallToolResult::error(message: String) -> CallToolResult;

// Content Types
Content::text(text: String) -> Content;
Content::image(data: String, mime_type: String) -> Content;

// Error Construction
ErrorData::invalid_params(message: &str, data: Option<Value>) -> ErrorData;
ErrorData::internal_error(message: &str) -> ErrorData;

// Schema Generation
Json<T> where T: Serialize + Deserialize + JsonSchema;
// Automatically generates JSON schema from T

// Server Handler Methods
async fn on_initialized(&self, ctx: NotificationContext<RoleServer>);
async fn on_progress(&self, param: ProgressNotificationParam, ctx: NotificationContext<RoleServer>);
async fn on_cancelled(&self, param: CancelledNotificationParam, ctx: NotificationContext<RoleServer>);
```

### Transport Creation

```rust
// Stdio (stdin/stdout)
let transport = (stdin(), stdout());

// Custom AsyncRead/AsyncWrite
// Use appropriate transport type for your use case

// Child Process
TokioChildProcess::new(Command::new("server-binary"))

// SSE Server
// Use appropriate transport type for your use case
```

## Configuration

### Feature Matrix

| Feature | Purpose | For Servers | Default |
|---------|---------|-------------|---------|
| `server` | Server support | Required | Yes |
| `client` | Client support | No | No |
| `macros` | Procedural macros | Recommended | No |

### Environment Variables

No required environment variables. Logging can be configured via `tracing` crate:

```rust
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // server code...
}
```

### Server Info Configuration

```rust
#[tool_handler]
impl MyServer {
    async fn get_info(&self) -> rmcp::ServerInfo {
        rmcp::ServerInfo {
            name: "my-server".to_string(),
            version: "1.0.0".to_string(),
            ..Default::default()
        }
    }
}
```

## Common Patterns

### Tool with Parameters

```rust
use serde::{Deserialize, Serialize};
use schemars::JsonSchema;

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct AddRequest {
    #[schemars(description = "First number")]
    pub a: i32,
    #[schemars(description = "Second number")]
    pub b: i32,
}

#[tool_router]
impl Calculator {
    #[tool(description = "Add two numbers")]
    pub async fn add(&self, params: AddRequest) -> Result<CallToolResult, ErrorData> {
        let result = params.a + params.b;
        Ok(CallToolResult::success(vec![
            Content::text(format!("{} + {} = {}", params.a, params.b, result)),
        ]))
    }
}
```

### Structured JSON Output with Schema

```rust
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct CalculationResult {
    #[schemars(description = "Result value")]
    pub result: i32,
    #[schemars(description = "Operation performed")]
    pub operation: String,
}

#[tool_router]
impl Calculator {
    #[tool]
    pub async fn complex_calc(&self) -> Result<CallToolResult, ErrorData> {
        let output = CalculationResult {
            result: 42,
            operation: "complex".to_string(),
        };

        // Json wrapper auto-generates schema from CalculationResult
        Ok(CallToolResult::success(vec![
            Content::text(serde_json::to_string(&output)?),
        ]))
    }
}
```

### Error Handling Pattern

```rust
#[tool_router]
impl FileServer {
    #[tool(description = "Read file contents")]
    pub async fn read_file(&self, path: String) -> Result<CallToolResult, ErrorData> {
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                Ok(CallToolResult::success(vec![
                    Content::text(content),
                ]))
            }
            Err(e) => {
                // Return error through result structure (LLM can see it)
                Ok(CallToolResult::error(format!("Failed to read {}: {}", path, e)))
            }
        }
    }
}
```

### Shared State Pattern

```rust
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct DatabaseServer {
    db: Arc<Mutex<HashMap<String, String>>>,
}

impl DatabaseServer {
    pub fn new() -> Self {
        Self {
            db: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    #[tool(description = "Store key-value pair")]
    pub async fn store(&self, key: String, value: String) -> Result<CallToolResult, ErrorData> {
        let mut db = self.db.lock().await;
        db.insert(key, value);
        Ok(CallToolResult::success(vec![
            Content::text("Stored successfully".to_string()),
        ]))
    }
}
```

### Server with Custom Initialization

```rust
#[tool_handler]
impl MyServer {
    pub fn new() -> Self {
        Self {
            // initialization
        }
    }

    async fn get_info(&self) -> rmcp::ServerInfo {
        rmcp::ServerInfo {
            name: "MyServer".to_string(),
            version: "0.1.0".to_string(),
        }
    }

    async fn on_initialized(&self, _ctx: rmcp::NotificationContext<rmcp::RoleServer>) {
        tracing::info!("Client connected!");
    }

    #[tool(description = "Do something")]
    pub async fn do_something(&self) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![
            Content::text("Done!".to_string()),
        ]))
    }
}
```

### Multiple Tools in One Server

```rust
#[tool_router]
impl MultiToolServer {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
        }
    }

    #[tool(description = "Tool 1")]
    async fn tool_one(&self) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![Content::text("Tool 1".to_string())]))
    }

    #[tool(description = "Tool 2")]
    async fn tool_two(&self, param: String) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![Content::text(format!("Tool 2: {}", param))]))
    }

    #[tool(description = "Tool 3")]
    async fn tool_three(&self) -> Result<CallToolResult, ErrorData> {
        let state = self.state.lock().await;
        Ok(CallToolResult::success(vec![Content::text(format!("State: {:?}", state))]))
    }
}
```

## CLI Tools

rmcp itself is a library, not a CLI tool. However, server binaries created with rmcp can be:

- Run directly: `./my-mcp-server` (listens on stdio)
- Invoked via cargo: `cargo run`
- Installed globally: `cargo install --path .`
- Used in client configuration files (Claude, Cursor, etc.)

For testing MCP servers:

```bash
# Use official MCP Inspector
npx @modelcontextprotocol/inspector <command-to-start-server>

# Example with cargo
npx @modelcontextprotocol/inspector cargo run
```

## Integration Notes

### Build System Integration

rmcp servers are standard Rust binaries. Standard Cargo features apply:

```toml
[dependencies]
rmcp = { version = "0.8.5", features = ["server"] }

[[bin]]
name = "my-mcp-server"
path = "src/main.rs"
```

### Client Configuration (Cursor/Claude)

MCP servers are configured in `~/.cursor/mcp.json` or `~/.claude/mcp.json`:

```json
{
  "mcpServers": {
    "MyServer": {
      "command": "cargo",
      "args": ["run", "--release"]
    }
  }
}
```

Or for installed binary:

```json
{
  "mcpServers": {
    "MyServer": {
      "command": "/path/to/installed/binary"
    }
  }
}
```

### Feature Combinations

**Minimal Server** (stdio only):
```toml
rmcp = { version = "0.8.5", features = ["server"] }
```

**Full Featured Server**:
```toml
rmcp = { version = "0.8.5", features = ["server", "macros"] }
```

**HTTP Server**:
```toml
rmcp = { version = "0.8.5", features = ["server"] }
```

### Rust Edition Compatibility

- **0.8.5**: Works with `edition = "2024"` (Rust 1.85+)

### Transport Setup

For stdio transport, use tokio's built-in stdin/stdout handles:

```rust
use tokio::io::{stdin, stdout};

// Create transport as a tuple
let transport = (stdin(), stdout());

// Use with service
let service = my_service.serve(transport).await?;
service.waiting().await?;
```

## Troubleshooting

### Service initialization timeout
- **Cause**: Missing `#[tokio::main]` or incorrect transport
- **Solution**: Ensure `#[tokio::main]` macro on main function and transport is properly initialized

### Cannot find `#[tool]` macro
- **Cause**: Missing `macros` feature (optional)
- **Solution**: Add `macros` feature to Cargo.toml: `rmcp = { version = "0.8.5", features = ["server", "macros"] }`

### `Clone` not implemented
- **Cause**: Struct with `#[tool_router]` doesn't derive `Clone`
- **Solution**: Add `#[derive(Clone)]` to your server struct

### Tool not appearing in discovery
- **Cause**: Tool method is not `async` or `#[tool]` macro not applied
- **Solution**: Ensure `#[tool]` macro is applied to `async fn` inside service impl block

### Serialization errors on parameters
- **Cause**: Tool parameter type doesn't implement `Deserialize`
- **Solution**: Derive `Deserialize` and `Serialize` on parameter struct

### Schema generation fails
- **Cause**: Parameter type doesn't implement `JsonSchema`
- **Solution**: Derive `JsonSchema` from `schemars` on parameter struct; use `#[schemars(...)]` for field documentation

### "Waiting for client" hangs forever
- **Cause**: Transport not connected or client not sending initialize request
- **Solution**: Test with MCP Inspector: `npx @modelcontextprotocol/inspector <your-command>`

### Shared state mutation issues
- **Cause**: Using `std::sync::Mutex` instead of `tokio::sync::Mutex` in async code
- **Solution**: Replace `std::sync::Mutex` with `tokio::sync::Mutex` for all shared state in async functions

### Protocol version mismatch
- **Cause**: Outdated MCP client or mismatched `get_info()` response
- **Solution**: Verify server returns correct protocol version in `ServerInfo`; update client configuration

### Tool call never returns
- **Cause**: Async operation hanging or missing error handling
- **Solution**: Add timeouts using `tokio::time::timeout()`, ensure all error paths return properly

### Multiple tools conflict in routing
- **Cause**: Duplicate tool names or identical signatures
- **Solution**: Ensure each `#[tool]` method has unique name; different parameter types can have same names

### Transport creation errors
- **Cause**: Incorrect transport tuple or missing imports
- **Solution**: Ensure you have `use tokio::io::{stdin, stdout};` and create transport as `(stdin(), stdout())`

## Example Projects

### Counter Server (Official Example)

Structure:
- `src/main.rs` - Entry point with stdio transport
- Service with counter tool using shared state

Tool features:
- Shared state with `Arc<Mutex<i32>>`
- Simple increment operation
- Error handling through MCP result structure

### Weather Server (Hypothetical Example)

Features:
- Multiple tools (get_weather, get_forecast)
- External API integration
- Error handling for missing data
- Structured parameter validation

Integration:
- Async HTTP requests
- JSON response handling
- Configuration management

Both examples follow the standard `#[tool_router]` pattern with proper async handling and error propagation.