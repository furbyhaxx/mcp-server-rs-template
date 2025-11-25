// Pre-generation hook for Rust MCP Server Template
// This script runs before files are generated for validation

print("🔍 Pre-generation validation starting...");

// Get project variables
let project_name = "{{ project_name }}";
let crate_name = "{{ crate_name }}";
let binary_name = "{{ binary_name }}";
let enable_http_transport = {{ enable_http_transport }};
let http_port = {{ http_port }};

// Validation functions
fn is_valid_crate_name(name) {
    // Basic validation for Rust crate names
    let pattern = /^[a-z][a-z0-9_-]*$/;
    pattern.test(name) && name.len() >= 1 && name.len() <= 100;
}

fn is_valid_binary_name(name) {
    // Basic validation for binary names
    let pattern = /^[a-zA-Z][a-zA-Z0-9_-]*$/;
    pattern.test(name) && name.len() >= 1 && name.len() <= 100;
}

fn is_valid_port(port) {
    let port_num = to_number(port);
    port_num >= 1024 && port_num <= 65535;
}

// Validate crate name
if !is_valid_crate_name(crate_name) {
    print("❌ Invalid crate name: " + crate_name);
    print("💡 Crate names must:");
    print("   • Start with a lowercase letter");
    print("   • Contain only lowercase letters, numbers, underscores, and hyphens");
    print("   • Be 1-100 characters long");
    throw "Invalid crate name";
}
print("✓ Crate name is valid: " + crate_name);

// Validate binary name
if !is_valid_binary_name(binary_name) {
    print("❌ Invalid binary name: " + binary_name);
    print("💡 Binary names must:");
    print("   • Start with a letter");
    print("   • Contain only letters, numbers, underscores, and hyphens");
    print("   • Be 1-100 characters long");
    throw "Invalid binary name";
}
print("✓ Binary name is valid: " + binary_name);

// Validate HTTP port if HTTP transport is enabled
if enable_http_transport {
    if !is_valid_port(http_port) {
        print("❌ Invalid HTTP port: " + http_port);
        print("💡 Port must be between 1024 and 65535");
        throw "Invalid HTTP port";
    }
    print("✓ HTTP port is valid: " + http_port);
}

// Validate project name
if project_name.len() == 0 {
    print("❌ Project name cannot be empty");
    throw "Empty project name";
}
print("✓ Project name is valid: " + project_name);

// Check for potential conflicts
if crate_name == "rmcp" || crate_name == "tokio" || crate_name == "serde" {
    print("⚠️  Warning: Using crate name '" + crate_name + "' which conflicts with common dependencies");
    print("💡 Consider using a different name to avoid namespace conflicts");
}

if binary_name == "cargo" || binary_name == "rustc" {
    print("⚠️  Warning: Using binary name '" + binary_name + "' which conflicts with Rust tooling");
    print("💡 Consider using a different name to avoid command conflicts");
}

// Print configuration summary
print("");
print("📋 Project Configuration Summary:");
print("   • Project name: " + project_name);
print("   • Crate name: " + crate_name);
print("   • Binary name: " + binary_name);
print("   • HTTP transport: " + (enable_http_transport ? "enabled (port " + http_port + ")" : "disabled"));
print("");

print("✅ Pre-generation validation completed successfully!");