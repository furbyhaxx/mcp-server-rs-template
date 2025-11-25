# Rust MCP Server Starter Template

[![Rust 2024](https://img.shields.io/badge/rust-2024-orange.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![cargo-generate](https://img.shields.io/badge/cargo--generate-compatible-brightgreen.svg)](https://github.com/cargo-generate/cargo-generate)

**🎉 Now cargo-generate compatible!** Generate your custom MCP server with a single command.

A production-ready, well-documented starter template for building [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) servers in Rust. This template provides a complete foundation with working examples, production logging, and flexible configuration.

## ✨ Features

- **🚀 Production Ready**: Complete implementation with comprehensive error handling and logging
- **🔧 Flexible Configuration**: TOML files + environment variables + CLI arguments (figment-based)
- **📝 Structured Logging**: Production logging with file rotation and multiple outputs (tracing ecosystem)
- **🌐 Multiple Transports**:
  - **stdio** transport for child process communication
  - **HTTP/SSE** transport for network communication with graceful shutdown
- **🛠️ Complete MCP Support**:
  - **Tools**: Callable functions with parameters and structured responses
  - **Resources**: Read-only data access for server metadata
  - **Prompts**: User-controlled templates for AI assistant interactions
- **📊 Example Implementations**:
  - Echo tool (simple string input/output)
  - Calculator tool (structured parameters with JSON result)
  - Stateful counter tool (demonstrates shared state with `Arc<Mutex<T>>`)
- **🏗️ Modular Architecture**: Library + binary pattern for easy extension and testing
- **🧪 Comprehensive Testing**: Unit tests and integration tests for both transports

## 🚀 Quick Start

### Prerequisites

- **Rust 1.85+** (Rust 2024 edition)
- cargo

## 🚀 Quick Start

### Recommended: Use cargo-generate

```bash
# Install cargo-generate if you don't have it
cargo install cargo-generate

# Generate your custom MCP server
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template

# Follow the prompts to customize your project!
```

### Manual Installation

```bash
# Clone the template
git clone https://github.com/yourusername/rmcp-starter-template.git
cd rmcp-starter-template

# Build the project
cargo build --release

# Run with stdio transport (default)
cargo run -- serve

# Run with explicit transport selection
cargo run -- serve --transport stdio
cargo run -- serve --transport http
```

### Test the Tools

Once running, you can interact with the built-in tools:

**Echo Tool:**
```bash
# Example MCP client interaction (simplified)
{
  "tool": "echo",
  "arguments": {
    "message": "Hello, MCP!"
  }
}
# Returns: "Echo: Hello, MCP!"
```

**Calculator Tool:**
```bash
{
  "tool": "calculate",
  "arguments": {
    "a": 10.5,
    "b": 5.2,
    "operation": "add"
  }
}
# Returns: {"result": 15.7, "operation": "add", "operands": [10.5, 5.2]}
```

**Counter Tools:**
```bash
{
  "tool": "get_counter"
}
# Returns: "Current counter value: 0"

{
  "tool": "increment_counter",
  "arguments": {
    "amount": 3
  }
}
# Returns: "Counter incremented by 3. New value: 3"

{
  "tool": "reset_counter"
}
# Returns: "Counter reset to 0"
```

## ⚙️ Configuration

The template supports three layers of configuration (in priority order):

1. **CLI Arguments** (highest priority)
2. **Environment Variables** (prefix: `MCP_`)
3. **TOML Files** (default: `config/default.toml`)

### Configuration Files

- **[`config/default.toml`](config/default.toml)**: Default configuration with sensible defaults
- **[`.env.example`](.env.example)**: Environment variable template

### Environment Variables

```bash
# Override server name
MCP_SERVER_NAME="my-mcp-server"

# Set log level to debug
MCP_LOGGING_LEVEL="debug"

# Configure HTTP transport port
MCP_TRANSPORT_HTTP_PORT="8080"

# Use only console logging (no file output)
MCP_LOGGING_TARGETS="console"
```

### CLI Usage

```bash
# Run with custom transport
cargo run -- serve --transport http

# View help and all options
cargo run -- --help
```

## 🏗️ Architecture

### Project Structure

```
rmcp-starter-template/
├── src/
│   ├── lib.rs                    # Public library API with prelude
│   ├── main.rs                   # CLI entry point
│   ├── cli.rs                    # Command-line interface (clap)
│   ├── config/                   # Configuration management (figment)
│   │   ├── mod.rs               # Config struct and loading logic
│   │   └── tests.rs             # Configuration tests
│   ├── logging/                  # Production logging setup (tracing)
│   │   └── mod.rs               # Logging initialization with rotation
│   ├── transport/                # Transport layer
│   │   ├── mod.rs               # Transport factory and abstraction
│   │   ├── stdio.rs             # stdio transport implementation
│   │   └── http.rs              # HTTP/SSE transport implementation
│   ├── service.rs                # MCP service with tools/resources/prompts
│   ├── service/
│   │   ├── tools.rs             # Tool parameter types and schemas
│   │   ├── resources.rs         # Resource implementations
│   │   ├── prompts.rs           # Prompt implementations
│   │   └── tests.rs             # Service tests
│   ├── error.rs                  # Comprehensive error handling (thiserror)
│   └── prelude.rs                # Common imports for convenience
├── config/
│   └── default.toml             # Default configuration
├── tests/                       # Integration tests
│   ├── stdio_integration.rs     # stdio transport tests
│   └── http_integration.rs      # HTTP transport tests
├── .env.example                 # Environment variable template
└── CHANGELOG.md                 # Version history
```

### Transport Factory Pattern

The template uses a transport factory pattern for extensibility:

```rust
// Dynamic transport creation
let transport_future = create_transport(transport, &config, service)?;

// Supports both stdio and HTTP transports
match transport {
    Transport::Stdio => stdio::serve(service).await,
    Transport::Http => http::serve(service, &config).await,
}
```

## 🔧 Extending the Template

### Adding a New Tool

1. **Define Parameters** (optional, for structured input):

```rust
// In src/service/tools.rs
use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct MyToolParams {
    /// Input text to process
    pub input: String,
    /// Optional processing mode
    pub mode: Option<String>,
}
```

2. **Implement Tool Function**:

```rust
// In src/service.rs
use rmcp_starter_template::service::tools::MyToolParams;

#[tool(description = "Process input text with optional mode")]
pub async fn my_tool(&self, #[arg] params: MyToolParams) -> Result<CallToolResult, ErrorData> {
    let mode = params.mode.as_deref().unwrap_or("default");
    let result = format!("Processed '{}' with mode '{}'", params.input, mode);

    Ok(CallToolResult::success(vec![Content::text(result)]))
}
```

3. **Tool is automatically discovered** via the `#[tool]` macro

### Adding a New Resource

```rust
// In src/service.rs, override the ServerHandler methods
async fn list_resources(&self) -> Result<Vec<Annotated<RawResource>>, Error> {
    vec![
        Annotated::new(
            RawResource::new("my://resource".into(), "My custom resource".into()),
        ),
    ]
}

async fn read_resource(&self, uri: &str) -> Result<ReadResourceResult, Error> {
    match uri {
        "my://resource" => {
            let content = Content::text("This is my resource content".to_string());
            Ok(ReadResourceResult {
                contents: vec![content],
            })
        }
        _ => Err(Error::invalid_params("Unknown resource URI")),
    }
}
```

### Adding a New Prompt

```rust
// In src/service.rs, extend the ServerHandler implementation
async fn list_prompts(&self) -> Result<Vec<Annotated<Prompt>>, Error> {
    vec![
        Annotated::new(Prompt {
            name: "my_prompt".into(),
            description: Some("My custom prompt template".into()),
            arguments: vec![
                PromptArgument {
                    name: "topic".into(),
                    description: Some("The topic to discuss".into()),
                    required: Some(true),
                },
            ],
        }),
    ]
}

async fn get_prompt(&self, name: &str, arguments: Option<GetPromptArguments>) -> Result<GetPromptResult, Error> {
    match name {
        "my_prompt" => {
            let args = arguments.ok_or_else(|| Error::invalid_params("Arguments required"))?;
            let topic = args.arguments
                .get("topic")
                .and_then(|v| v.as_str())
                .ok_or_else(|| Error::invalid_params("Missing 'topic' argument"))?;

            let message = PromptMessage {
                role: PromptRole::User,
                content: Content::text(format!("Tell me about {}", topic)),
            };

            Ok(GetPromptResult {
                description: Some(format!("Prompt about {}", topic)),
                messages: vec![message],
            })
        }
        _ => Err(Error::invalid_params("Unknown prompt name")),
    }
}
```

### Adding a New Transport

1. **Create transport module** in `src/transport/my_transport.rs`
2. **Implement serve function**:

```rust
pub async fn serve<S>(service: S) -> Result<()>
where
    S: ServerHandler + Send + Sync + Clone + 'static,
{
    // Your transport implementation here
    todo!("Implement your transport")
}
```

3. **Add enum variant** to `Transport` enum in `src/cli.rs`
4. **Update factory function** in `src/transport/mod.rs`

## 🧪 Development

### Building

```bash
cargo build
cargo build --release  # Optimized release build
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_config_loading

# Run with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration
```

### Code Quality

```bash
# Format code
cargo fmt

# Run linter (will fail on warnings)
cargo clippy -- -D warnings

# Check for formatting issues
cargo fmt -- --check

# Generate documentation
cargo doc --open
```

### Example Development Workflow

```bash
# 1. Create development configuration
cp .env.example .env
echo 'MCP_LOGGING_LEVEL="debug"' >> .env
echo 'MCP_LOGGING_TARGETS="console"' >> .env

# 2. Run with console logging for development
cargo run -- serve --transport stdio

# 3. Test changes
cargo test

# 4. Run quality checks
cargo fmt && cargo clippy -- -D warnings
```

## 🔍 Troubleshooting

### Common Issues

**"Transport not supported" error:**
- Ensure you're using `--transport stdio` or `--transport http`
- Check if the transport module is properly imported

**Configuration not loading:**
- Verify TOML syntax in `config/default.toml`
- Check environment variable names use `MCP_` prefix
- Use `RUST_LOG=debug` to see configuration loading details

**Logs not appearing:**
- Store the WorkerGuard: `let _guard = init_logging(&config)?;`
- Check log level: set `MCP_LOGGING_LEVEL=debug` for verbose output
- Verify log targets: `MCP_LOGGING_TARGETS=console+file`

### Log File Locations

- **Default**: `logs/mcp-server.log` (relative to project root)
- **Customizable**: Set `MCP_LOGGING_FILE` environment variable
- **Rotation**: Daily by default, configure via `MCP_LOGGING_ROTATION`

### Getting Help

- **Dependency Guides**: See [`.agents/instruction/external-dependencies/`](.agents/instruction/external-dependencies/) for detailed information about all dependencies
- **MCP Specification**: [Model Context Protocol Specification](https://spec.modelcontextprotocol.io/)
- **rmcp Documentation**: [Official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk)

### Debug Mode

```bash
# Enable debug logging
RUST_LOG=debug cargo run -- serve

# Show configuration details
MCP_LOGGING_LEVEL=debug cargo run -- serve
```

## 📚 Documentation

- **[Library API Documentation](https://docs.rs/rmcp-starter-template/)**: Generated from source code
- **[Dependency Guides](.agents/instruction/external-dependencies/)**: Comprehensive guides for all external dependencies
- **[CHANGELOG.md](CHANGELOG.md)**: Version history and changes

## 🛠️ Dependencies

| Dependency | Version | Purpose | Documentation |
|------------|---------|---------|---------------|
| **rmcp** | 0.8.5 | MCP protocol implementation | [Guide](.agents/instruction/external-dependencies/rmcp.md) |
| **clap** | 4.5.53 | CLI argument parsing | [Guide](.agents/instruction/external-dependencies/clap.md) |
| **figment** | 0.10.19 | Configuration management | [Guide](.agents/instruction/external-dependencies/figment.md) |
| **tokio** | 1.48.0 | Async runtime | [Guide](.agents/instruction/external-dependencies/tokio.md) |
| **tracing** | 0.1.41 | Structured logging | [Guide](.agents/instruction/external-dependencies/tracing.md) |
| **tracing-subscriber** | 0.3.20 | Log formatting/filtering | [Guide](.agents/instruction/external-dependencies/tracing-subscriber.md) |
| **tracing-appender** | 0.2.3 | File logging with rotation | [Guide](.agents/instruction/external-dependencies/tracing-appender.md) |
| **thiserror** | 2.0.17 | Error handling | [Guide](.agents/instruction/external-dependencies/thiserror.md) |
| **serde** | 1.0.228 | Serialization | Standard library |
| **serde_json** | 1.0.145 | JSON handling | Standard library |
| **tokio-util** | 0.7.17 | Async utilities (for cancellation tokens) | Standard library |

## 🤝 Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Follow Rust 2024 conventions
4. Add tests for new functionality
5. Update documentation
6. Run `cargo fmt && cargo clippy -- -D warnings && cargo test`
7. Submit a pull request

### Code Style

- Use `cargo fmt` for formatting
- Use `cargo clippy -- -D warnings` for linting (no warnings allowed)
- Follow Rust 2024 edition conventions
- Add `///` documentation for all public APIs
- Include doctest examples where helpful

## 📄 License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## 🎨 Template Customization

This template supports extensive customization through [cargo-generate](https://github.com/cargo-generate/cargo-generate):

### Available Customizations

- **Project Configuration**: Name, description, author, license
- **Transport Options**: stdio, HTTP with configurable ports
- **Tool Selection**: Choose which example tools to include
- **Logging Setup**: Log levels, file logging, rotation
- **Feature Flags**: Optional components and capabilities
- **Development vs Production**: Optimized defaults for each environment

### Example Customizations

```bash
# Minimal CLI server
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --enable-http-transport=false \
  --enable-file-logging=false

# Full-featured HTTP server
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --default-transport http \
  --http-port 8080 \
  --enable-all-features

# Production-ready setup
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --log-level warn \
  --author-name "Production Team" \
  --license MIT
```

📖 **For complete customization options**, see [TEMPLATE_USAGE.md](TEMPLATE_USAGE.md)

## 🔗 Resources

- **[Model Context Protocol Specification](https://spec.modelcontextprotocol.io/)**: Official MCP protocol specification
- **[MCP Official Documentation](https://modelcontextprotocol.io/docs)**: General MCP documentation and guides
- **[rmcp GitHub Repository](https://github.com/modelcontextprotocol/rust-sdk)**: Official Rust MCP implementation
- **[Rust 2024 Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/)**: Latest Rust features and conventions
- **[cargo-generate](https://github.com/cargo-generate/cargo-generate)**: Template generation tool

## 🙏 Acknowledgments

Built with [rmcp](https://github.com/modelcontextprotocol/rust-sdk), the official Rust implementation of the Model Context Protocol, and powered by [cargo-generate](https://github.com/cargo-generate/cargo-generate) for easy customization.

---

**Version**: 0.1.0
**Status**: Production Ready ✅