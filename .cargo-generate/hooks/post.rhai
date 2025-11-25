// Post-generation hook for Rust MCP Server Template
// This script runs after all files are generated to perform final setup

// Initialize logging
print("🚀 Post-generation setup starting...");

// Get project variables
let project_name = "{{ project_name }}";
let crate_name = "{{ crate_name }}";
let binary_name = "{{ binary_name }}";
let enable_http_transport = {{ enable_http_transport }};

// Function to replace content in a file
fn replace_file_content(path, old, new) {
    if fs::exists(path) {
        let content = fs::read_to_string(path);
        let updated = content.replace(old, new);
        fs::write(path, updated);
        print(`✓ Updated ${path}`);
    } else {
        print(`⚠️  File not found: ${path}`);
    }
}

// Function to create directories if they don't exist
fn ensure_dir(path) {
    if !fs::exists(path) {
        fs::create_dir_all(path);
        print(`✓ Created directory: ${path}`);
    }
}

// Create necessary directories
ensure_dir("logs");
print("✓ Created logs directory for file logging");

// Update gitignore to include logs directory
if fs::exists(".gitignore") {
    let gitignore = fs::read_to_string(".gitignore");
    if !gitignore.contains("logs/") {
        let updated = gitignore + "\n# Log files\nlogs/\n";
        fs::write(".gitignore", updated);
        print("✓ Updated .gitignore with logs directory");
    }
}

// Initialize git repository if not already initialized
if !fs::exists(".git") {
    // This would be done by the user manually
    print("📝 Note: Run 'git init' to initialize git repository");
}

// Create development configuration file with helpful defaults
let dev_config = "# Development Configuration for {{ crate_name }}
# This file overrides default.toml for development environment

[logging]
# More verbose logging for development
level = \"debug\"

# Console output is fine for development (stdio transport will force file-only)
targets = \"console\"

# No file rotation needed for development
{% if enable_file_logging %}rotation = \"never\"{% endif %}

[transport]
# Use stdio for development with Claude Desktop
default = \"stdio\"

{% if enable_http_transport %}
[transport.http]
# Use different port for development to avoid conflicts
port = {{ http_port | plus: 1000 }}
{% endif %}
";

fs::write("config/dev.toml", dev_config);
print("✓ Created config/dev.toml for development");

// Create production configuration file
let prod_config = "# Production Configuration for {{ crate_name }}
# This file overrides default.toml for production environment

[server]
# Override with production server name
# name = \"{{ crate_name }}-prod\"

[logging]
# Less verbose logging for production
level = \"warn\"

{% if enable_file_logging %}
# File logging only in production
targets = \"file\"

# Production log file location (adjust as needed)
file = \"/var/log/{{ crate_name }}/server.log\"

# Daily rotation for production
rotation = \"daily\"
{% endif %}

[transport]
# Use appropriate transport for production
default = \"{{ default_transport }}\"

{% if enable_http_transport %}
[transport.http]
# Production port and settings
port = {{ http_port }}
max_connections = 1000
timeout_secs = 60
{% endif %}

[transport.stdio]
# Larger buffer size for production stdio
buffer_size = 16384
";

fs::write("config/prod.toml", prod_config);
print("✓ Created config/prod.toml for production");

// Create environment example file
let env_example = "# Environment Variables for {{ crate_name }}
# Copy this file to .env and adjust values as needed

# Server Configuration
# MCP_SERVER_NAME={{ crate_name }}
# MCP_SERVER_VERSION=0.1.0

# Logging Configuration
# MCP_LOGGING_LEVEL={{ log_level }}
{% if enable_file_logging %}
# MCP_LOGGING_FILE=logs/{{ crate_name }}.log
# MCP_LOGGING_TARGETS=console+file
# MCP_LOGGING_ROTATION=daily
{% endif %}

# Transport Configuration
# MCP_TRANSPORT_DEFAULT={{ default_transport }}
{% if enable_http_transport %}
# MCP_TRANSPORT_HTTP_HOST={{ http_host }}
# MCP_TRANSPORT_HTTP_PORT={{ http_port }}
{% endif %}

# Stdio Configuration
# MCP_TRANSPORT_STDIO_BUFFER_SIZE=8192

# Rust Logging (for development)
# RUST_LOG=debug
";

fs::write(".env.example", env_example);
print("✓ Created .env.example with environment variable examples");

// Create a simple getting started script
let start_script = "#!/bin/bash
# Quick start script for {{ crate_name }}

set -e

echo \"🚀 Starting {{ crate_name }}...\"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo \"❌ Cargo is not installed. Please install Rust first.\"
    echo \"Visit: https://rustup.rs/\"
    exit 1
fi

# Build the project
echo \"📦 Building project...\"
cargo build

# Create logs directory if it doesn't exist
mkdir -p logs

# Run the server
echo \"🔧 Starting MCP server...\"
{% if enable_file_logging %}
echo \"📝 Logs will be written to logs/{{ crate_name }}.log\"
{% endif %}
echo \"🛑 Press Ctrl+C to stop the server\"
echo \"\"

cargo run -- serve
";

fs::write("start.sh", start_script);

// Make the start script executable on Unix systems
// Note: This would need to be done manually on Windows
print("✓ Created start.sh script");
print("💡 Run 'chmod +x start.sh' to make it executable");

// Print final instructions
print("");
print("🎉 Template generation completed successfully!");
print("");
print("📋 Next steps:");
print("   1. cd " + crate_name);
print("   2. cargo build");
print("   3. ./start.sh");
print("");
print("📚 Useful commands:");
print("   • cargo test          - Run tests");
print("   • cargo clippy        - Lint code");
print("   • cargo fmt           - Format code");
print("   • cargo doc --open    - View documentation");
print("");
print("⚙️  Configuration:");
print("   • config/default.toml - Default configuration");
print("   • config/dev.toml     - Development overrides");
print("   • config/prod.toml    - Production overrides");
print("   • .env.example        - Environment variables");
print("");
print("🔗 Integration:");
print("   • Add to Claude Desktop config:");
print("     \"{{ crate_name }}\": {");
print("       \"command\": \"$(pwd)/target/debug/{{ binary_name }}\",");
print("       \"args\": [\"serve\", \"--transport\", \"stdio\"]");
print("     }");
print("");
print("Happy coding! 🦀");