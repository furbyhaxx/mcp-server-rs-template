# Figment

**Version**: 0.10.3 | **Repository**: https://github.com/SergioBenitez/Figment | **Docs**: https://docs.rs/figment/0.10.3/figment/

## Installation

Add to `Cargo.toml`:
```toml
[dependencies]
figment = { version = "0.10", features = ["toml"] }
# Additional features: "json", "yaml", "env" (env is auto-included)
```

For all formats:
```toml
figment = { version = "0.10", features = ["toml", "json", "yaml"] }
```

Figment requires Rust 1.56+. Licensed under MIT OR Apache-2.0.

## Important Infos

1. **Core Design**: Figment is a "semi-hierarchical configuration" library that combines multiple configuration sources (providers) using a fluent API. All configuration values carry metadata about their origin.

2. **Merge vs Join Semantics**:
   - `merge()`: New provider values REPLACE existing values with same key
   - `join()`: New provider values are IGNORED if key already exists (first-wins)
   - Understanding this distinction is critical for correct configuration layering

3. **Profile-Based Organization**: Configurations are organized by profiles (development, production, staging, etc.). The special "global" profile supersedes all others when extracting values.

4. **Serde Integration**: All extracted configurations must implement `Deserialize`. Figment leverages serde's deserialization framework for type conversion and validation.

5. **Type Safety**: Configuration extraction is type-safe. Invalid types or missing required fields produce detailed error messages that include the configuration source location.

6. **Metadata Tracking**: Every value extracted knows its origin (source name, file path, line number). This enables debugging and detailed error reporting.

## Where to find more infos

- Official docs: https://docs.rs/figment/0.10.3/figment/
- Provider trait reference: https://docs.rs/figment/0.10.3/figment/trait.Provider.html
- Error module: https://docs.rs/figment/0.10.3/figment/error/index.html
- Value module: https://docs.rs/figment/0.10.3/figment/value/index.html
- GitHub repository: https://github.com/SergioBenitez/Figment
- Rocket framework configuration (uses figment): https://rocket.rs/guide/master/configuration/

## Quick Start

### Basic Configuration Structure

```rust
use figment::Figment;
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    database_url: String,
    port: u16,
    debug: bool,
}

fn main() -> Result<(), figment::Error> {
    let config: Config = Figment::new().extract()?;
    println!("Config: {:?}", config);
    Ok(())
}
```

### Load from TOML, Environment, Defaults

```rust
use figment::{Figment, providers::{Serialized, Toml, Env}};

let config: Config = Figment::new()
    .merge(Serialized::defaults(Config {
        database_url: "localhost".into(),
        port: 5432,
        debug: false,
    }))
    .merge(Toml::file("App.toml"))
    .merge(Env::prefixed("APP_"))
    .extract()?;
```

### Load Only from Environment Variables

```rust
use figment::providers::Env;

let config: Config = Figment::from(Env::prefixed("APP_")).extract()?;
```

### Split Environment Variables for Nested Structures

```rust
use figment::providers::Env;

// For env vars like: APP_SERVER_HOST=0.0.0.0 APP_SERVER_PORT=8080
// Maps to: server.host and server.port
let figment = Figment::new()
    .merge(Env::prefixed("APP_").split("_"));

#[derive(Deserialize)]
struct Config {
    server: Server,
}

#[derive(Deserialize)]
struct Server {
    host: String,
    port: u16,
}

let config: Config = figment.extract()?;
```

### Select Specific Profile

```rust
use figment::Profile;

let config: Config = Figment::new()
    .merge(Toml::file("App.toml"))
    .select(Profile::new("production"))
    .extract()?;
```

### Extract Subset of Configuration

```rust
// Extract only the 'database' key
let db_config = figment.extract_inner("database")?;

// Extract a specific value
let port: u16 = figment.extract_inner("server.port")?;
```

## Core Concepts

- **Provider**: A trait-implementing type that supplies configuration data. Examples: `Env`, `Toml`, `Json`, `Serialized`, custom types.

- **Figment**: The combiner type that orchestrates provider merging/joining and value extraction. Can be passed around and composed.

- **Merge**: Combines a new provider, replacing values for duplicate keys. Use for layering configuration sources in priority order.

- **Join**: Combines a new provider, keeping existing values for duplicate keys (first-wins semantics). Use for fallback/default scenarios.

- **Profile**: Case-insensitive configuration environment identifier (e.g., "default", "production", "debug"). Special "global" profile applies universally.

- **Metadata**: Information about a value's origin: source name, file path, interpolation function. Attached to every extracted value.

- **Dict**: Type alias for `Map<String, Value>`. Represents a configuration dictionary/object.

- **Value**: Enum representing all possible configuration value types (string, integer, float, boolean, array, dictionary, null).

- **Tag**: Identifies a value in the figment by profile and key path. Used for metadata lookup.

- **Source**: Metadata field indicating where a value originated (file path, environment variable name, code location, etc.).

## API Reference

### Figment Construction

```rust
// Create empty figment
Figment::new()

// Create from single provider
Figment::from(provider)

// Builder-style creation
Figment::new()
    .merge(provider1)
    .join(provider2)
```

### Provider Operations

```rust
figment.merge(provider)      // New values replace old values
figment.join(provider)       // New values ignored if key exists
```

### Profile Management

```rust
figment.select(Profile::new("staging"))  // Set active profile
figment.profile()                         // Get current profile: Profile
figment.profiles()                        // Get all profiles with configs
```

### Extraction

```rust
let config: Config = figment.extract()?;              // Extract full struct
let value = figment.extract_inner("key")?;            // Extract at key path
let raw = figment.find_value("key")?;                 // Get raw Value
```

### Metadata Lookup

```rust
figment.find_metadata("key")              // Get Metadata for key: Option<Metadata>
figment.metadata()                        // Iterator over all Metadata entries
figment.get_metadata(tag)                 // Get Metadata by tag
```

### Env Provider Methods

```rust
Env::raw()                                // All environment variables
Env::prefixed("APP_")                     // Filter by prefix, strip prefix
Env::prefixed("APP_").split("_")         // Split on delimiter for nesting
Env::prefixed("APP_").ignore(&["SKIP"])   // Exclude specific keys
Env::prefixed("APP_").only(&["PORT"])     // Include only specific keys
Env::prefixed("APP_").filter(|key| ...)   // Custom filter function
Env::prefixed("APP_").map(|key| ...)      // Custom key transformation
Env::raw().profile(Profile::new("dev"))   // Set target profile
Env::raw().global()                       // Convenience for global profile
```

### Toml Provider Methods

```rust
Toml::file("App.toml")                    // Load from file
Toml::string(r#"key = "value""#)         // Parse from string
```

### Serialized Provider

```rust
use figment::providers::Serialized;

Serialized::defaults(config_instance)     // Use struct as defaults
Serialized::from(value, "source_name")    // Use any serializable value
```

### Error Handling

```rust
let result: Result<Config, figment::Error> = figment.extract();

if let Err(e) = result {
    // e.kind() -> Kind enum (InvalidType, MissingField, etc.)
    // e.metadata() -> Metadata (source, location)
    // e.to_string() -> Detailed error message
    eprintln!("{}", e);
}
```

## Configuration

### TOML File Structure

```toml
# Default profile (nameless)
database_url = "postgresql://localhost"
port = 5432
debug = true

# Profile-specific sections
[dev]
debug = true
database_url = "postgresql://localhost:5433"

[prod]
debug = false
database_url = "postgresql://prod-server:5432"

# Nested structures
[server]
host = "0.0.0.0"
port = 8080
tls_enabled = true

[server.tls]
cert_path = "/etc/certs/server.crt"
key_path = "/etc/certs/server.key"
```

### Environment Variable Patterns

| Pattern | Example | Behavior |
|---------|---------|----------|
| Raw | `DATABASE_URL=postgres://...` | All env vars, lowercase keys |
| Prefixed | `APP_PORT=8080` | Filter by prefix, strip prefix |
| Prefixed + Split | `APP_SERVER_PORT=8080` | Create nested structure at splits |
| Case handling | `app_port` or `APP_PORT` | Lookups are case-insensitive |
| Delimiter | `APP_SERVER_TLS_CERT=path` | Split on underscore (default) creates nesting |

### Custom Delimiter for Splitting

```rust
use figment::providers::Env;

// Use dot instead of underscore for nesting
Env::prefixed("APP_").map(|key| key.replace("__", "."))

// Example: APP_SERVER__HOST=0.0.0.0 creates server.host
```

### Profile Selection via Environment

```rust
use figment::Profile;

let profile = Profile::from_env_or("APP_ENV", "dev");
// Sets profile from APP_ENV env var, defaults to "dev"

let figment = Figment::new()
    .merge(Toml::file("App.toml"))
    .select(profile)
    .extract()?;
```

## Common Patterns

### Pattern 1: Layered Configuration (Most Common)

```rust
use figment::{Figment, providers::{Serialized, Toml, Env}};
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    host: String,
    port: u16,
    tls_enabled: bool,
}

let config: Config = Figment::new()
    .merge(Serialized::defaults(Config {
        host: "127.0.0.1".into(),
        port: 8080,
        tls_enabled: false,
    }))
    .merge(Toml::file("config.toml").nested())  // Load from file
    .merge(Env::prefixed("APP_"))                // Override with env vars
    .extract()?;
```

### Pattern 2: Environment-Specific Profiles

```rust
use figment::{Figment, Profile, providers::{Toml, Env}};

let env = std::env::var("ENV").unwrap_or_else(|_| "dev".into());
let profile = Profile::new(&env);

let config: Config = Figment::new()
    .merge(Toml::file("config.toml"))
    .select(profile)
    .extract()?;
```

### Pattern 3: Nested Configuration Structures

```rust
#[derive(Deserialize)]
struct Config {
    #[serde(default)]
    server: ServerConfig,
    #[serde(default)]
    database: DatabaseConfig,
}

#[derive(Deserialize, Default)]
struct ServerConfig {
    host: String,
    port: u16,
}

#[derive(Deserialize, Default)]
struct DatabaseConfig {
    url: String,
    pool_size: u32,
}

// TOML file:
// [server]
// host = "0.0.0.0"
// port = 8080
// [database]
// url = "postgres://..."
// pool_size = 10

// Environment variables:
// APP_SERVER_HOST=0.0.0.0
// APP_DATABASE_POOL_SIZE=20
```

### Pattern 4: Extract and Validate

```rust
use figment::value::Value;

// Extract raw value first
let raw: Value = figment.extract_inner("port")?;

// Then deserialize with validation
let port: u16 = figment.extract_inner("port")?;

// Or pattern match on raw Value
match raw {
    Value::Num(n) => println!("Number: {}", n),
    Value::String(s) => println!("String: {}", s),
    Value::Bool(b) => println!("Boolean: {}", b),
    Value::Array(arr) => println!("Array with {} items", arr.len()),
    Value::Dict(dict) => println!("Object with {} keys", dict.len()),
    Value::Null => println!("Null"),
}
```

### Pattern 5: Join for Defaults, Merge for Overrides

```rust
let figment = Figment::new()
    .join(Toml::file("defaults.toml"))     // Fill gaps only
    .merge(Toml::file("config.toml"))      // Override everything
    .merge(Env::prefixed("APP_"));         // Final runtime overrides
```

### Pattern 6: Multiple Files with Profiles

```rust
let figment = Figment::new()
    .merge(Toml::file("config/defaults.toml"))
    .merge(Toml::file("config/shared.toml"))
    .merge(Toml::file(format!("config/{}.toml", env)))  // env-specific
    .merge(Env::prefixed("APP_"))
    .select(Profile::new(&env))
    .extract()?;
```

## CLI Tools

Figment itself provides no CLI tools. It is a library for reading configuration. However, it integrates well with CLI argument parsers:

**With clap** (recommended integration pattern):
```rust
use clap::Parser;
use figment::providers::Serialized;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    config: Option<String>,
}

let args = Args::parse();

let figment = Figment::new()
    .merge(Toml::file("default.toml"))
    .merge(Toml::file(args.config.unwrap_or("config.toml")))
    .merge(Env::prefixed("APP_"));
```

## Integration Notes

### With Serde

Figment requires deserialization targets to implement `Deserialize`. All serde attributes work:
- `#[serde(default)]` - Provide default if field missing
- `#[serde(rename = "field_name")]` - Map JSON/TOML key to different Rust field
- `#[serde(skip)]` - Don't deserialize this field
- `#[serde(flatten)]` - Flatten nested structures

### With Build Systems

**Cargo features** are optional and additive:
- Default: only `Serialized` and `Env` providers available
- Add `toml` feature: enables `Toml` provider
- Add `json` feature: enables `Json` provider
- Add `yaml` feature: enables `Yaml` provider

No conditional compilation needed; use `#[cfg(feature = "toml")]` only if supporting configurations without the feature.

### With Async Code

Figment is synchronous and blocking-safe. Use it to initialize application config at startup:

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load config synchronously during startup
    let config: Config = Figment::new()
        .merge(Toml::file("config.toml"))
        .merge(Env::prefixed("APP_"))
        .extract()?;

    // Now use config in async code
    run_server(config).await
}
```

### RelativePathBuf Magic

The `magic` module provides special types that extract metadata from figment:

```rust
use figment::value::magic::RelativePathBuf;

#[derive(Deserialize)]
struct Config {
    cert_path: RelativePathBuf,  // Relative to config file location
}

// If config.toml is at /etc/app/config.toml
// and contains: cert_path = "certs/server.crt"
// Then RelativePathBuf will be /etc/app/certs/server.crt
```

### Workspace and Re-export Pattern

For libraries exposing configuration:

```rust
pub struct MyConfig { /* ... */ }

impl MyConfig {
    pub fn figment() -> figment::Figment {
        use figment::{Figment, providers::Serialized};
        Figment::new()
            .merge(Serialized::defaults(MyConfig { /* defaults */ }))
    }
}

// Users can then do:
let config: MyConfig = MyConfig::figment()
    .merge(Toml::file("MyApp.toml"))
    .extract()?;
```

## Troubleshooting

- **MissingField error**: Required field not in any provider. Add `#[serde(default)]` to make it optional or provide the field in a configuration source.

- **InvalidType error**: Wrong type for field (e.g., string instead of number). Check TOML syntax and environment variable format. TOML-like syntax required for env vars: `PORT=8080` (not quoted) for numbers, `DEBUG=true` for booleans.

- **UnknownField error**: TOML/JSON has field not in struct. Add the field to struct, use `#[serde(deny_unknown_fields)]` to catch typos, or `#[serde(flatten)]` for flexibility.

- **Environment variable not detected**: Verify prefix matches exactly. Env::prefixed("APP_") only reads variables starting with "APP_". Use `Env::raw()` for all variables.

- **Split not creating nested structure**: Remember `split()` replaces the delimiter with dots. `APP_SERVER_PORT` with `split("_")` becomes `server.port` only if the struct has a `server` field containing a `port` field.

- **Profile selection not working**: Profiles in TOML must match exactly (case-insensitive). Use `[profile_name]` for sections. `Profile::new("prod")` matches `[prod]` in TOML.

- **Serde rename conflicts with split**: Figment cannot handle both snake_case field names AND nested structures from split at the same time. Choose one approach (snake_case OR nesting).

- **Detailed error messages missing source**: Call `.to_string()` on error. Use `error.metadata()` for source information (filename, line number).

- **Custom provider not implementing metadata correctly**: Return metadata with `.source()` indicating file path or description. Use `.interpolater()` to customize how key paths are displayed in errors.

- **Value extraction ambiguity**: Explicitly specify the type: `figment.extract_inner::<u16>("port")?` instead of relying on type inference.
