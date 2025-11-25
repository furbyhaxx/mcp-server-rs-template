# clap

**Version**: 4.5.53 | **Repository**: https://github.com/clap-rs/clap | **Docs**: https://docs.rs/clap/latest/clap/

## Installation

```bash
# Basic installation (Builder API only)
cargo add clap

# With Derive API (RECOMMENDED)
cargo add clap --features derive

# With all features
cargo add clap --all-features
```

Add to `Cargo.toml`:
```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
```

## Important Infos

**clap** is the most popular CLI argument parser for Rust with 562M+ downloads. Two main APIs exist:

1. **Derive API** (Recommended): Struct-based with procedural macros. Cleaner, more readable, slower compile times.
2. **Builder API** (Advanced): Programmatic construction. More flexible, faster compile times, verbose code.

**Key Philosophy**: clap handles version, help, completions, error messages, and typo suggestions automatically. No `.unwrap()` outside tests—always handle errors with `Result<T, E>`.

**MSRV**: Supports last two minor Rust releases (currently 1.74+).

## Where to find more infos

- Official Derive Tutorial: https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html
- Derive Cookbook: https://docs.rs/clap/latest/clap/_derive/_cookbook/index.html
- FAQ: https://docs.rs/clap/latest/clap/_faq/index.html
- Builder API Docs: https://docs.rs/clap/latest/clap/builder/index.html
- GitHub Examples: https://github.com/clap-rs/clap/tree/master/examples
- ValueEnum Trait: https://docs.rs/clap/latest/clap/trait.ValueEnum.html
- ArgAction Enum: https://docs.rs/clap/latest/clap/enum.ArgAction.html

## Quick Start

### Derive API (Most Common)

```rust
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about = "My CLI app", long_about = None)]
struct Args {
    /// A simple positional argument
    name: String,

    /// An optional named argument
    #[arg(short, long)]
    output: Option<String>,

    /// A flag (boolean)
    #[arg(short, long)]
    verbose: bool,

    /// Multiple values
    #[arg(short, long)]
    input_files: Vec<String>,
}

fn main() {
    let args = Args::parse();
    println!("Name: {}", args.name);
}
```

### Builder API (Low-level)

```rust
use clap::{Command, Arg};

fn main() {
    let matches = Command::new("MyApp")
        .version("1.0")
        .about("Does something")
        .arg(Arg::new("name")
            .help("A name")
            .required(true)
            .index(1))
        .get_matches();

    let name = matches.get_one::<String>("name");
    println!("Name: {:?}", name);
}
```

## Core Concepts

- **Parser**: Top-level struct/Command that contains all arguments
- **Positional Arguments**: Arguments identified by position (no flag), e.g., `program FILE`
- **Options**: Named arguments that take values, e.g., `--output FILE` or `-o FILE`
- **Flags**: Boolean arguments that don't take values, e.g., `--verbose` or `-v`
- **Subcommands**: Nested commands under parent, e.g., `git commit` where `commit` is subcommand
- **ArgAction**: Behavior when argument is encountered (Set, Append, SetTrue, Count, etc.)
- **ValueEnum**: Trait for enum-based restricted values with automatic parsing
- **ArgGroup**: Collection of related arguments with group-level constraints
- **Derive Macros**: `#[derive(Parser)]`, `#[derive(Subcommand)]`, `#[derive(ValueEnum)]`

## API Reference

### Derive API Core Attributes

| Attribute | Location | Purpose | Example |
|-----------|----------|---------|---------|
| `#[command(...)]` | Struct | Configure parser/command | `#[command(version, about)]` |
| `#[arg(...)]` | Field | Configure argument | `#[arg(short, long)]` |
| `#[derive(Parser)]` | Struct | Enable CLI parsing | `#[derive(Parser)]` |
| `#[derive(Subcommand)]` | Enum | Enable subcommand parsing | `#[derive(Subcommand)]` |
| `#[derive(ValueEnum)]` | Enum | Enable enum value parsing | `#[derive(ValueEnum)]` |

### Common `#[command(...)]` Attributes

```rust
#[derive(Parser)]
#[command(
    version = "1.0",                          // Version string
    author = "Author Name",                   // Author info
    about = "Short description",              // Brief help
    long_about = "Longer description",        // Detailed help
    arg_required_else_help = true,            // Show help if no args
    subcommand_required = true,               // Require subcommand
)]
struct Args {
    // ...
}
```

### Common `#[arg(...)]` Attributes

```rust
#[derive(Parser)]
struct Args {
    /// Short and long options
    #[arg(short, long)]
    output: String,

    /// Short option only
    #[arg(short)]
    verbose: bool,

    /// With default value
    #[arg(short, long, default_value = "default")]
    config: String,

    /// Required positional
    file: String,

    /// Optional positional
    optional_arg: Option<String>,

    /// Multiple values
    #[arg(short, long)]
    inputs: Vec<String>,

    /// Restricted values (enum)
    #[arg(short, long, value_enum)]
    format: OutputFormat,

    /// Help text
    #[arg(short, long, help = "Set output file")]
    out: Option<String>,

    /// Hide from help
    #[arg(long, hide = true)]
    hidden: bool,

    /// Make required
    #[arg(required = true)]
    mandatory: String,

    /// Conflicting arguments
    #[arg(long, conflicts_with = "other_arg")]
    exclusive: bool,

    /// Requires another argument
    #[arg(long, requires = "other_arg")]
    dependent: bool,
}
```

### Builder API Core Methods

| Method | Purpose | Example |
|--------|---------|---------|
| `Command::new(name)` | Create command | `Command::new("myapp")` |
| `Arg::new(id)` | Create argument | `Arg::new("input")` |
| `.short(char)` | Single char flag | `.short('o')` → `-o` |
| `.long(string)` | Multi-char flag | `.long("output")` → `--output` |
| `.help(string)` | Help text | `.help("Set output file")` |
| `.required(bool)` | Make required | `.required(true)` |
| `.action(ArgAction)` | Set behavior | `.action(ArgAction::Append)` |
| `.value_parser(parser)` | Parse & validate | `.value_parser(clap::value_parser!(u32))` |
| `.default_value(string)` | Default value | `.default_value("output.txt")` |
| `.index(usize)` | Positional position | `.index(1)` |
| `.num_args(range)` | Value count | `.num_args(1..)` for one or more |
| `.value_enum` | Enum parser | `.value_enum` for restricted values |

### ArgAction Values

| Action | Purpose | Default Value |
|--------|---------|---|
| `Set` | Store value (error if repeated) | For options |
| `Append` | Store multiple occurrences | `Vec<T>` |
| `SetTrue` | Boolean flag (true when present) | `false` |
| `SetFalse` | Boolean flag (false when present) | `true` |
| `Count` | Count occurrences | `u8` starting at 0 |
| `Help` | Show help message | Not set |
| `Version` | Show version | Not set |

## Configuration

### Feature Flags

```toml
clap = { version = "4.5", features = [
    "derive",      # Procedural macros for Derive API (RECOMMENDED)
    "cargo",       # Auto-read version from Cargo.toml
    "deprecated",  # Support deprecated features (not recommended)
    "wrap_help",   # Wrap help text at terminal width
    "suggestions", # Suggest corrections for misspelled commands
    "env",         # Support environment variables for values
] }
```

### Environment Variables

```rust
#[derive(Parser)]
struct Args {
    /// Override with MY_VAR environment variable
    #[arg(short, long, env = "MY_VAR")]
    config: String,
}
```

### Version from Cargo.toml

```rust
#[derive(Parser)]
#[command(version)]  // Auto-reads Cargo.toml version
struct Args {}

// Or manually set:
#[command(version = env!("CARGO_PKG_VERSION"))]
```

## Common Patterns

### Basic Subcommands

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cli")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the server
    Serve {
        #[arg(short, long)]
        port: u16,
    },
    /// Stop the server
    Stop,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Serve { port } => println!("Serving on {}", port),
        Commands::Stop => println!("Stopping"),
    }
}
```

### Enum-Based Values with Transport Selection

```rust
use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
enum Transport {
    /// HTTP transport
    Http,
    /// WebSocket transport
    Ws,
    /// gRPC transport
    Grpc,
}

#[derive(Parser)]
struct ServeArgs {
    /// Select transport protocol
    #[arg(short, long, value_enum)]
    transport: Transport,

    #[arg(short, long, default_value = "8080")]
    port: u16,
}

// Use it
fn main() {
    let args = ServeArgs::parse();
    match args.transport {
        Transport::Http => println!("Using HTTP"),
        Transport::Ws => println!("Using WebSocket"),
        Transport::Grpc => println!("Using gRPC"),
    }
}
```

### Subcommand with Transport

```rust
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
enum Transport {
    Http,
    Ws,
    Grpc,
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start server with specific transport
    Serve {
        /// Transport protocol
        #[arg(short, long, value_enum)]
        transport: Transport,

        /// Port to listen on
        #[arg(short, long, default_value = "8080")]
        port: u16,

        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Serve { transport, port, verbose } => {
            println!("Serving on {}", port);
            println!("Transport: {:?}", transport);
            if verbose {
                println!("Verbose mode enabled");
            }
        }
    }
}
```

### Global Arguments (Available in All Subcommands)

```rust
#[derive(Parser)]
struct Cli {
    /// Verbose output across all subcommands
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        #[arg(short, long)]
        name: String,
    },
}
```

### Flattening Arguments from Another Struct

```rust
#[derive(Parser)]
struct CommonArgs {
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    common: CommonArgs,

    #[command(subcommand)]
    command: Commands,
}
```

### Multiple Values and Vec Types

```rust
#[derive(Parser)]
struct Args {
    /// Multiple input files
    #[arg(short, long)]
    inputs: Vec<String>,

    /// Comma-separated values
    #[arg(short, long, value_delimiter = ',')]
    tags: Vec<String>,

    /// Collect remaining args
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    remaining: Vec<String>,
}
```

### ArgGroup for Mutual Exclusivity

```rust
use clap::ArgGroup;

#[derive(Parser)]
#[command(group = ArgGroup::new("output").required(true))]
struct Args {
    #[arg(short, long, group = "output")]
    file: Option<String>,

    #[arg(short, long, group = "output")]
    stdout: bool,
}
```

### Custom Value Validation

```rust
fn validate_port(s: &str) -> Result<u16, String> {
    let port: u16 = s.parse()
        .map_err(|_| "Port must be a number".to_string())?;
    if port < 1024 {
        Err("Port must be >= 1024".to_string())
    } else {
        Ok(port)
    }
}

#[derive(Parser)]
struct Args {
    #[arg(short, long, value_parser = validate_port)]
    port: u16,
}
```

## CLI Tools

clap does not provide separate CLI tools. Instead, it:

1. **Generates help automatically**: `--help` or `-h`
2. **Generates version automatically**: `--version` or `-V`
3. **Suggests command corrections**: When user types wrong subcommand
4. **Provides shell completions**: Via `clap_complete` crate (separate feature)

### Testing CLI During Development

```bash
# Show help
cargo run -- --help

# Show version
cargo run -- --version

# Test with arguments
cargo run -- --input file.txt --verbose

# Test subcommand
cargo run -- serve --port 9000 --transport http
```

## Integration Notes

### With Error Handling

Always use `Result` types, never `.unwrap()`:

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    file: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    // Process with ?
    process_file(&args.file)?;
    Ok(())
}
```

### Build System Integration

Use `#[command(version)]` with `cargo` feature:

```toml
[dependencies]
clap = { version = "4.5", features = ["derive", "cargo"] }
```

```rust
#[derive(Parser)]
#[command(version)]  // Automatically reads from Cargo.toml
struct Args {}
```

### Custom Types with FromStr

```rust
use std::str::FromStr;

struct CustomType(String);

impl FromStr for CustomType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err("Cannot be empty".to_string())
        } else {
            Ok(CustomType(s.to_string()))
        }
    }
}

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    custom: CustomType,
}
```

### With Serde

```rust
use clap::Parser;
use serde::{Deserialize, Serialize};

#[derive(Parser, Serialize, Deserialize)]
struct Args {
    #[arg(short, long)]
    name: String,
}
```

## Troubleshooting

### Common Issues

- **"expected `bool`, found struct `clap::ArgMatches`"**: Using Builder API syntax in Derive. Use `#[arg(short, long)]` attributes instead of `Arg::new()`.

- **"the trait bound `YourEnum: ValueEnum` is not satisfied"**: Missing `#[derive(ValueEnum)]` on enum or missing `value_enum` in `#[arg(...)]`.

- **"argument is required"**: Field not marked `Option<T>` and no `default_value` provided. Either make optional with `Option<T>` or add `#[arg(required = false)]`.

- **"unrecognized subcommand"**: Typo in enum variant name or missing `#[derive(Subcommand)]`. Check exact spelling.

- **"positional argument comes before named arguments"**: Reorder fields in struct—positionals should come after options/flags, or use `index()` explicitly.

- **Vector fields show empty**: Use `#[arg(short, long)]` on Vec fields—clap auto-detects Vec and uses `Append` action.

- **Conflicts with `Future` trait from Rust 2024**: Use fully qualified syntax: `<T as YourTrait>::method()` to disambiguate.

### Best Practices

- **Use Derive API**: Cleaner, more maintainable. Only use Builder API for advanced cases.
- **Always use `Result<T, E>`**: Never `.unwrap()` outside tests. Handle errors gracefully.
- **Test with `Command::debug_assert()`**: In tests, catch config errors at compile time.
- **Validate early**: Use `value_parser` or custom validation for domain constraints.
- **Use subcommands**: For multi-operation CLIs, organize with subcommands instead of many flags.
- **Global args for common flags**: Use `global = true` for flags needed in all subcommands.
- **Help text matters**: Provide clear `help` and `long_help` for every argument.
- **Default values explicitly**: Use `default_value` for clarity, not implicit defaults.
- **Type-safe enums**: Prefer `#[derive(ValueEnum)]` over string parsing for restricted values.
- **Environment variable support**: Use `env = "VAR_NAME"` for override capability.

### Debugging

Enable feature gates for better error messages:

```toml
[dev-dependencies]
clap = { version = "4.5", features = ["derive"] }
```

Use `debug_assert()` in tests:

```rust
#[test]
fn verify_app() {
    use clap::CommandFactory;
    Args::command().debug_assert();
}
```

## Builder API vs Derive API

### When to Use Builder API

- Complex dynamic argument construction
- Compile-time optimization critical
- Need argument ordering/indexing details
- Legacy code migration
- Extreme flexibility requirements

### When to Use Derive API (RECOMMENDED)

- Most new projects
- Clarity and maintainability priority
- Compile time not critical
- Type-safe parsing preferred
- Reduced boilerplate desired

### Example: Same CLI in Both

**Derive API:**
```rust
#[derive(Parser)]
struct Args {
    name: String,
    #[arg(short)]
    verbose: bool,
}
```

**Builder API:**
```rust
Command::new("cli")
    .arg(Arg::new("name").index(1).required(true))
    .arg(Arg::new("verbose").short('v'))
```
