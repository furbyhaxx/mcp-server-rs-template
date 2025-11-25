# Configuration Files

This directory contains configuration files for different environments.

## Files

- `default.toml` - Sensible defaults for general use
- `dev.toml` - Development-optimized settings
- `prod.toml` - Production-optimized settings
- `README.md` - This documentation

## Usage

### Method 1: Copy and Replace
Copy the desired configuration to replace `default.toml`:

```bash
# For development
cp config/dev.toml config/default.toml

# For production
cp config/prod.toml config/default.toml
```

### Method 2: Environment Variables
Keep `default.toml` and override specific settings via environment variables:

```bash
# Development overrides
export MCP_LOGGING_LEVEL="debug"
export MCP_TRANSPORT_HTTP_PORT="3001"

# Production overrides
export MCP_LOGGING_LEVEL="warn"
export MCP_LOGGING_TARGETS="file"
export MCP_TRANSPORT_DEFAULT="http"
```

## Configuration Differences

### Development (`dev.toml`)
- **Logging**: Debug level, console+file output, hourly rotation
- **Transport**: stdio default, HTTP on port 3001
- **Performance**: Smaller buffers, longer timeouts for debugging
- **Server Name**: Includes "-dev" suffix

### Production (`prod.toml`)
- **Logging**: Warn level, file-only output, daily rotation
- **Transport**: HTTP default, port 3000, higher connection limits
- **Performance**: Larger buffers, shorter timeouts for reliability
- **Security**: Uses system log directory, recommends localhost binding

### Default (`default.toml`)
- **Logging**: Info level, console+file output, daily rotation
- **Transport**: stdio default, HTTP on port 3000
- **Performance**: Balanced settings for general use

## Configuration Hierarchy

Settings are applied in this order (highest priority last):

1. `config/default.toml` (base configuration)
2. Environment variables with `MCP_` prefix
3. CLI arguments (highest priority)

## Environment Variable Reference

All configuration settings can be overridden via environment variables:

```bash
# Server settings
MCP_SERVER_NAME="my-mcp-server"
MCP_SERVER_VERSION="1.0.0"

# Logging settings
MCP_LOGGING_LEVEL="debug|info|warn|error"
MCP_LOGGING_FILE="/path/to/logfile.log"
MCP_LOGGING_TARGETS="console|file|console+file"
MCP_LOGGING_ROTATION="daily|hourly|minutely|never"

# Transport settings
MCP_TRANSPORT_DEFAULT="stdio|http"
MCP_TRANSPORT_HTTP_PORT="3000"
MCP_TRANSPORT_HTTP_HOST="0.0.0.0|127.0.0.1"
MCP_TRANSPORT_HTTP_MAX_CONNECTIONS="100"
MCP_TRANSPORT_HTTP_TIMEOUT_SECS="30"
MCP_TRANSPORT_STDIO_BUFFER_SIZE="8192"
```

## Security Considerations

### Production Deployment
- Use environment variables for sensitive values
- Consider binding to `127.0.0.1` instead of `0.0.0.0` if not externally accessible
- Use absolute paths for log files
- Set appropriate file permissions on configuration files

### Development
- Avoid committing sensitive values to version control
- Use `.env` file for local environment variables (see `.env.example`)
- Consider using different ports to avoid conflicts with other services

## Examples

### Development Setup
```bash
# Use development config
cp config/dev.toml config/default.toml

# Run with development settings
cargo run -- serve --transport stdio

# Override specific settings
MCP_LOGGING_LEVEL="trace" cargo run -- serve
```

### Production Setup
```bash
# Use production config
cp config/prod.toml config/default.toml

# Set production environment variables
export MCP_LOGGING_FILE="/var/log/mcp/mcp-server.log"
export MCP_TRANSPORT_HTTP_HOST="127.0.0.1"
export MCP_TRANSPORT_HTTP_PORT="8080"

# Run with production settings
cargo run --release -- serve --transport http
```