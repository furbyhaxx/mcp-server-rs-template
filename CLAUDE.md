# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a **production-ready Rust MCP (Model Context Protocol) server starter template** built using the official `rmcp` Rust SDK. The project provides a well-architected foundation for developers to create MCP servers that can communicate with AI assistants like Claude Desktop through standardized interfaces.

**Important**: If you struggle with `rmcp`, lookup it's official github repo which contains many examples (https://github.com/modelcontextprotocol/rust-sdk) THIS IS THE ONLY rust mcp SDK to use, NOTHING ELSE

## Architecture

The project follows a clean 4-layer architecture:

1. **Binary Layer** (`main.rs`): CLI parsing, initialization, orchestration
2. **Transport Layer** (`transport/`): stdio and HTTP transport implementations with factory pattern
3. **Service Layer** (`service.rs`): MCP protocol logic, tools, resources
4. **Foundation Layer**: Configuration, logging, error handling

### Key Components

- **Transport Factory Pattern**: `transport::create_transport()` provides dynamic transport selection (stdio ✅ implemented, HTTP 🚧 planned)
- **Hierarchical Configuration**: 3-layer system (CLI > Environment Variables > TOML files) using `figment`
- **TemplateService**: Example MCP service with `echo` and `increment` tools demonstrating shared state with `Arc<Mutex<T>>`
- **Production Logging**: Structured logging with rotation using tracing ecosystem

## Development Commands

### Build and Test
```bash
cargo build                    # Development build
cargo build --release          # Production build
cargo test                     # Run tests
cargo fmt                      # Format code
cargo clippy -- -D warnings    # Lint code
cargo doc --open               # Generate and open documentation
```

### Running the Server
```bash
# Run with default stdio transport
cargo run -- serve

# Explicitly specify transport
cargo run -- serve --transport stdio
cargo run -- serve --transport http  # HTTP transport planned

# Override with environment variables
MCP_LOGGING_LEVEL=debug cargo run
MCP_TRANSPORT_HTTP_PORT=8080 cargo run
```

## Configuration System

The template uses a hierarchical configuration system (CLI > Environment Variables > TOML):

**Environment Variable Mapping:**
- `MCP_SERVER_NAME` → `config.server.name`
- `MCP_LOGGING_LEVEL` → `config.logging.level`
- `MCP_TRANSPORT_HTTP_PORT` → `config.transport.http.port`

Default configuration is in `config/default.toml`.

## MCP Service Implementation

Services must implement `Clone` and use `Arc<Mutex<T>>` for shared state:

```rust
pub struct TemplateService {
    counter: Arc<Mutex<i32>>,
}

// Tools use #[tool] macro for automatic discovery
#[tool(description = "Echo back the input message")]
pub async fn echo(&self, message: String) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData>
```

## Transport Layer

The transport factory provides a clean abstraction:

```rust
// Returns boxed futures for flexible async execution
pub fn create_transport<S>(
    transport: Transport,
    config: &Config,
    service: S,
) -> Result<Pin<Box<dyn Future<Output = Result<()>> + Send>>>
```

**Current Status:**
- stdio transport: ✅ Fully implemented using `(stdin(), stdout())`
- HTTP transport: 🚧 Planned (streamable HTTP with Server-Sent Events)

## Important Implementation Details

### Logging Setup
```rust
// IMPORTANT: Store guard in named variable to ensure log flushing!
let _guard = logging::init_logging(&config.logging)?;
```

### Error Handling
Uses `thiserror 2.0` with comprehensive error types and source chaining.

### Rust 2024 Edition
Requires Rust 1.85+ and uses latest async patterns. Future trait imports may cause ambiguity - use fully qualified syntax.

## External Dependencies

Comprehensive guides are available in `.agents/instruction/external-dependencies/` for:
- rmcp - MCP SDK usage patterns
- tokio - Async runtime best practices
- thiserror - Error handling patterns
- figment - Configuration management
- tracing ecosystem - Structured logging
- clap - CLI argument parsing

## Current Implementation Status

✅ **Completed:**
- Core architecture with proper separation of concerns
- Complete hierarchical configuration system
- Production-ready logging with rotation
- Comprehensive error handling
- Full CLI interface with clap
- stdio transport implementation
- Transport factory abstraction
- Example TemplateService with working tools

🚧 **Planned:**
- HTTP transport implementation
- MCP resources and prompts
- Integration test suite
- Additional implementation examples