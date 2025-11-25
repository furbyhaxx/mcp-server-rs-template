# Cargo Generate Template Usage Guide

This document provides comprehensive instructions for using the Rust MCP Server Template with `cargo-generate`.

## Prerequisites

- **Rust 1.85+** with Rust 2024 edition
- **cargo-generate** - Install with `cargo install cargo-generate`

## Quick Start

### Basic Usage

```bash
# Install cargo-generate if you haven't already
cargo install cargo-generate

# Generate a new MCP server project
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template

# Follow the prompts to customize your project
```

### Advanced Usage with Custom Parameters

```bash
# Generate with custom parameters
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --name my-awesome-mcp-server \
  --crate-name my-mcp-server \
  --project-description "My awesome MCP server for AI assistants" \
  --author-name "Your Name" \
  --author-email "you@example.com" \
  --binary-name my-server \
  --enable-http-transport \
  --http-port 8080 \
  --default-transport http \
  --enable-all-tools
```

## Template Variables

### Project Metadata

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `project_name` | string | `my-mcp-server` | Human-readable project name |
| `crate_name` | string | `{{ project_name | kebab_case }}` | Rust package identifier |
| `project_description` | string | `A custom MCP server` | Project description |
| `author_name` | string | `Your Name` | Author name |
| `author_email` | string | `you@example.com` | Author email |
| `binary_name` | string | `mcp-server` | Executable binary name |
| `license` | choice | `MIT OR Apache-2.0` | Project license |

### Transport Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `default_transport` | choice | `stdio` | Default transport (stdio/http) |
| `enable_http_transport` | boolean | `true` | Enable HTTP transport support |
| `http_port` | string | `3000` | HTTP port number |
| `http_host` | string | `0.0.0.0` | HTTP bind address |

### Server Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `server_name` | string | `{{ project_name }}` | MCP server identification |
| `server_instructions` | string | `A production-ready Rust MCP server` | Server instructions for clients |

### Feature Selection

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `enable_echo_tool` | boolean | `true` | Include echo tool example |
| `enable_calculator_tool` | boolean | `true` | Include calculator tool |
| `enable_counter_tools` | boolean | `true` | Include stateful counter tools |
| `enable_resources` | boolean | `true` | Enable MCP resources |
| `enable_prompts` | boolean | `true` | Enable MCP prompts |

### Logging Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `log_level` | choice | `info` | Default log level |
| `enable_file_logging` | boolean | `true` | Enable file logging |

### Development Options

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `enable_examples` | boolean | `true` | Include example implementations |
| `enable_tests` | boolean | `true` | Include comprehensive test suite |

## Usage Examples

### 1. Basic CLI Tool Server

```bash
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --name my-cli-server \
  --enable-http-transport=false \
  --enable-file-logging=false \
  --enable-examples=false
```

Result: Minimal CLI MCP server with stdio transport only.

### 2. Full-Featured HTTP Server

```bash
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --name my-http-server \
  --default-transport http \
  --http-port 8080 \
  --enable-all-features
```

Result: Full-featured MCP server with HTTP transport and all tools enabled.

### 3. Production-Ready Server

```bash
cargo generate --git https://github.com/furbyhaxx/mcp-server-rs-template \
  --name production-server \
  --author-name "Production Team" \
  --author-email "prod@company.com" \
  --log-level warn \
  --enable-file-logging=true \
  --license MIT
```

Result: Production-oriented MCP server with conservative logging settings.

## Post-Generation Setup

### 1. Build and Test

```bash
cd your-project-name
cargo build
cargo test
cargo run -- serve
```

### 2. Configuration

The template generates several configuration files:

- `config/default.toml` - Default configuration
- `config/dev.toml` - Development overrides (created by post hook)
- `config/prod.toml` - Production overrides (created by post hook)
- `.env.example` - Environment variable examples

### 3. Claude Desktop Integration

Add to your Claude Desktop configuration (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

```json
{
  "mcpServers": {
    "your-project-name": {
      "command": "/path/to/your/target/release/your-binary-name",
      "args": ["serve", "--transport", "stdio"]
    }
  }
}
```

### 4. Docker Deployment

A Docker-ready setup is included. Build and run:

```bash
docker build -t your-mcp-server .
docker run -p 3000:3000 your-mcp-server
```

## Customization Guide

### Adding Custom Tools

1. Define your tool parameters in `src/service/tools.rs`
2. Implement the tool method in `src/service.rs`:

```rust
#[tool(description = "Your custom tool description")]
pub async fn your_tool(
    &self,
    Parameters(params): Parameters<YourToolParams>,
) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
    // Your implementation here
}
```

### Adding Custom Resources

Implement in `src/service/resources.rs` and handle in the `read_resource` method.

### Adding Custom Prompts

Define prompts in `src/service/prompts.rs` and handle in the `get_prompt` method.

### Custom Transports

Implement new transport in `src/transport/` and add to the transport factory.

## Environment Variables

All configuration can be overridden via environment variables with `MCP_` prefix:

```bash
# Server configuration
export MCP_SERVER_NAME=my-custom-server
export MCP_LOGGING_LEVEL=debug
export MCP_TRANSPORT_HTTP_PORT=8080

# Run with overrides
cargo run -- serve
```

## Feature Flags

The generated Cargo.toml includes optional features:

```bash
# Build with all features
cargo build --all-features

# Build specific features
cargo build --features http,metrics

# Build with default features
cargo build --no-default-features --features stdio
```

Available features:
- `http` - HTTP transport support
- `file-logging` - File logging support
- `examples` - Include example implementations
- `metrics` - Server metrics collection
- `dev` - Development features (examples + metrics)
- `prod` - Production features (http + file-logging)

## Troubleshooting

### Build Issues

1. **Rust Version**: Ensure you have Rust 1.85+ for Rust 2024 edition
2. **Dependencies**: Run `cargo update` if dependency conflicts occur
3. **Feature Conflicts**: Check that requested features are compatible

### Runtime Issues

1. **Port Conflicts**: Change HTTP port if already in use
2. **Permission Issues**: Ensure log directory is writable
3. **Transport Issues**: Verify transport configuration matches your use case

### Template Generation Issues

1. **Invalid Variables**: Ensure all provided values meet validation requirements
2. **Naming Conflicts**: Avoid using names that conflict with Rust keywords or common crates
3. **Path Issues**: Ensure you have write permissions in the target directory

## Support

For issues with:
- **Template Generation**: Check cargo-generate documentation
- **Rust Compilation**: Consult Rust documentation and error messages
- **MCP Protocol**: Refer to Model Context Protocol specification
- **This Template**: Open an issue on the GitHub repository

## Contributing

To contribute improvements to the template:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly with different parameter combinations
5. Submit a pull request

---

**Happy coding with Rust MCP! 🦀**