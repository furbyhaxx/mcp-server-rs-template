# thiserror

**Version**: 2.0.17 | **Repository**: https://github.com/dtolnay/thiserror | **Docs**: https://docs.rs/thiserror/2.0.17/

## Installation

```bash
cargo add thiserror
```

For optional std support (default enabled; disable for no_std):
```bash
cargo add thiserror --default-features false
```

## Important Infos

1. **Purpose**: `thiserror` provides a `#[derive(Error)]` macro to implement `std::error::Error` trait without boilerplate. It generates identical code to manual implementations.

2. **Library vs Application**: Use `thiserror` for libraries exposing error types to callers. Use `anyhow` for applications where errors bubble up without programmatic handling.

3. **Version 2.0 Breaking Changes**:
   - Tuple structs cannot mix numerical positional access `{0}` with additional positional format arguments—use named parameters instead
   - Direct dependency on `thiserror` is now required (previously, you could depend on it indirectly)
   - New `r#source` field name allows opting out of automatic `source()` detection for fields named `source`

4. **Zero API Footprint**: The derive macro produces standard `std::error::Error` implementations. Switching between handwritten and thiserror-derived impls is not a breaking change.

5. **Public API Consideration**: Mark error enums with `#[non_exhaustive]` to allow adding variants without breaking users' pattern matches.

## Where to find more infos

- Official README with examples: https://github.com/dtolnay/thiserror#readme
- Full API reference: https://docs.rs/thiserror/2.0.17/thiserror/
- Comprehensive Rust guide: https://google.github.io/comprehensive-rust/error-handling/thiserror.html
- Error handling deep dive: https://lpalmieri.com/posts/error-handling-rust/

## Quick Start

### Basic Error Enum

```rust
use thiserror::Error;
use std::io;

#[derive(Error, Debug)]
pub enum DataError {
    #[error("data store disconnected")]
    Disconnect(#[from] io::Error),

    #[error("key not found: {0}")]
    NotFound(String),

    #[error("unknown error")]
    Unknown,
}
```

Usage:
```rust
fn connect() -> Result<(), DataError> {
    std::fs::read_to_string("file.txt")?;  // ? auto-converts io::Error
    Ok(())
}
```

### Error with Multiple Fields

```rust
#[derive(Error, Debug)]
#[error("invalid header (expected {expected:?}, found {found:?})")]
pub struct HeaderError {
    expected: String,
    found: String,
}
```

### Transparent Error (Opaque Wrapper)

```rust
#[derive(Error, Debug)]
#[error(transparent)]
pub struct OpaqueError(#[from] Box<dyn std::error::Error + Send + Sync>);
```

Or for anyhow integration:
```rust
#[derive(Error, Debug)]
pub enum LibError {
    #[error("io error")]
    Io(#[from] io::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
```

## Core Concepts

**Error Trait**: Standard library's `std::error::Error` provides `source()` method for error chaining and `provide()` method (nightly only) for backtrace support.

**Display vs Debug**: `#[error("...")]` generates `Display` impl; error types must independently derive `Debug` (manual or via `#[derive(Debug)]`).

**Error Chaining**: Fields marked with `#[source]` or `#[from]` are exposed via `source()` method, enabling error chain traversal.

**From Trait**: `#[from]` automatically generates `From<T>` impl, enabling `?` operator for automatic error conversion.

**Field Interpolation**: Messages support `{field_name}` for named fields, `{0}`, `{1}` for tuple fields, format specs like `{:?}`, `{:#?}`.

**Backtrace Capture**: Fields typed as `std::backtrace::Backtrace` are auto-detected and provided via `Error::provide()` (requires nightly 1.73+).

**Non-Exhaustive Pattern**: Marking enums as `#[non_exhaustive]` allows adding variants in future versions without breaking user code.

## API Reference

### Attributes

| Attribute | Location | Effect |
|-----------|----------|--------|
| `#[derive(Error)]` | Enum/Struct | Implements `std::error::Error` + `Display` |
| `#[error("msg")]` | Variant/Struct | Sets `Display` message with field interpolation |
| `#[error(transparent)]` | Variant/Struct | Delegates `Display` and `source()` to inner type |
| `#[from]` | Field | Auto-generates `From<T>` impl; marks as error source |
| `#[source]` | Field | Marks field as underlying error (for `source()` method) |
| `#[backtrace]` | Field | Captures/forwards backtrace from `std::backtrace::Backtrace` |

### Message Interpolation Syntax

```rust
#[derive(Error, Debug)]
pub enum Example {
    // Tuple field access
    #[error("error at position {0}")]
    Position(usize),

    // Named field access
    #[error("expected {expected}, got {found}")]
    Mismatch { expected: String, found: String },

    // Debug formatting
    #[error("invalid value: {value:?}")]
    Invalid { value: Box<dyn std::fmt::Debug> },

    // Custom expression (additional format argument)
    #[error("out of range (max={max})", max = 100)]
    OutOfRange(i32),
}
```

## Configuration

### Cargo.toml Feature Flags

```toml
[dependencies]
thiserror = "2.0"                              # Default: std enabled
thiserror = { version = "2.0", default-features = false }  # no_std
```

### Environment-Specific

| Use Case | Configuration |
|----------|---|
| Std environments (web, desktop, CLI) | Default (std enabled) |
| Embedded/no_std | Use alternative: `thiserror-no-std`, `thiserror-core`, or `no-std-thiserror` |
| Backtrace capture | Rust nightly 1.73+; must have `Backtrace` field in error type |
| Anyhow integration | Add `anyhow` to dependencies; use `#[error(transparent)]` variant |

## Common Patterns

### Pattern 1: Library Error with Multiple Concrete Variants

```rust
#[derive(Error, Debug)]
#[non_exhaustive]  // Allow adding variants without breaking users
pub enum ParseError {
    #[error("unexpected end of input")]
    UnexpectedEof,

    #[error("invalid token: {0}")]
    InvalidToken(char),

    #[error("i/o error")]
    Io(#[from] std::io::Error),
}

// User code
fn parse() -> Result<(), ParseError> {
    std::fs::read_to_string("file.txt")?  // Converts io::Error via #[from]
}

// Caller can pattern match
match parse() {
    Err(ParseError::InvalidToken(c)) => println!("bad char: {}", c),
    Err(e) => eprintln!("error: {}", e),
    Ok(()) => println!("success"),
}
```

### Pattern 2: Transparent Error for Opaque Error Type

```rust
#[derive(Error, Debug)]
#[error(transparent)]
pub struct LibError(Box<dyn std::error::Error + Send + Sync>);

impl LibError {
    pub fn new(err: impl std::error::Error + Send + Sync + 'static) -> Self {
        LibError(Box::new(err))
    }
}

// Allows changing internal error representation without breaking API
fn get_error() -> Result<(), LibError> {
    // Can return any error type
    Err(LibError::new(std::io::Error::last_os_error()))
}
```

### Pattern 3: Anyhow Integration for Flexibility

```rust
#[derive(Error, Debug)]
pub enum MixedError {
    #[error("parse failed")]
    Parse(#[from] std::num::ParseIntError),

    #[error("i/o failed")]
    Io(#[from] std::io::Error),

    // Catch-all for ad-hoc errors from anyhow
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

fn operation() -> Result<i32, MixedError> {
    let num = "42".parse()?;         // ParseIntError
    let text = std::fs::read_to_string("file.txt")?;  // io::Error

    if text.is_empty() {
        return Err(anyhow::anyhow!("file is empty").into());  // Other variant
    }

    Ok(num)
}
```

### Pattern 4: Error with Backtrace (Nightly Only)

```rust
use std::backtrace::Backtrace;

#[derive(Error, Debug)]
#[error("database error: {message}")]
pub struct DbError {
    message: String,
    backtrace: Backtrace,
}

// Backtrace auto-captured in From impl
impl From<sqlx::Error> for DbError {
    fn from(err: sqlx::Error) -> Self {
        DbError {
            message: err.to_string(),
            backtrace: Backtrace::capture(),
        }
    }
}

// Or use automatic backtrace capture with #[from]
#[derive(Error, Debug)]
pub enum QueryError {
    #[error("query failed")]
    Sqlx(#[from] sqlx::Error),

    #[backtrace]
    backtrace: Backtrace,
}
```

### Pattern 5: Custom Display Without Attributes

```rust
#[derive(Error, Debug)]
pub struct CustomError {
    code: u32,
    message: String,
}

impl std::fmt::Display for CustomError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

// Can coexist with #[error(...)] on other variants
#[derive(Error, Debug)]
pub enum MixedError {
    #[error("parse error at line {0}")]
    Parse(usize),

    #[error(transparent)]
    Custom(#[from] CustomError),
}
```

### Pattern 6: Error Enum with Additional Context

```rust
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("request failed: {message}")]
    Request {
        message: String,
        status: u16,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[error("validation failed")]
    Validation(#[from] std::num::ParseIntError),
}

// Usage
fn make_request() -> Result<(), ApiError> {
    let err = ApiError::Request {
        message: "not found".to_string(),
        status: 404,
        source: Box::new(std::io::Error::last_os_error()),
    };
    Err(err)
}
```

## CLI Tools

`thiserror` is a compile-time macro and provides no CLI tools. It integrates into the Rust compiler via procedural macros during `cargo build`.

## Integration Notes

### Build System
- **Compilation**: Procedural macro; compile time is negligible compared to main code
- **Feature flags**: Disable `default-features` to use in `no_std` environments (then use alternatives like `thiserror-no-std`)
- **MSRV (Minimum Supported Rust Version)**: 1.56+ for `thiserror` 2.0

### Dependency Management
```toml
[dependencies]
thiserror = "2.0"

[dependencies.thiserror]
version = "2.0"
features = []  # No public features; only std/no_std control via default-features
```

### Compatibility Notes
- **Works with std::error::Error**: Generates identical trait impls to handwritten code
- **Compatible with anyhow**: Recommended pattern is `#[error(transparent)]` variant for anyhow::Error
- **serde**: Error types are not automatically serializable; implement serde::Serialize manually if needed
- **Display/Debug separation**: Must derive or implement `Debug` separately; `#[error(...)]` only generates `Display`

### MCP Server Considerations
For MCP server libraries:
1. Define error enum with `#[non_exhaustive]` to allow future extension
2. Use `#[from]` for common dependencies (std::io::Error, serde_json::Error, etc.)
3. Consider `#[error(transparent)]` variant for wrapping external errors
4. Document error variants in public API documentation
5. Use clear, user-facing message text in `#[error("...")]` attributes

## Troubleshooting

### Issue: Cannot use `#[from]` on multiple variants with same error type

**Cause**: `#[from]` generates a unique `From<T>` impl; Rust doesn't allow overlapping trait impls.

**Solution**: Use explicit `map_err()`:
```rust
#[derive(Error, Debug)]
pub enum Error {
    #[error("network error")]
    Network(std::io::Error),

    #[error("parse error")]
    Parse(std::io::Error),  // Cannot auto-derive From
}

fn operation() -> Result<(), Error> {
    std::fs::read("file.txt")
        .map_err(|e| Error::Network(e))?;
    Ok(())
}
```

### Issue: Tuple variant with `{0}` and additional format arguments fails

**Cause**: Version 2.0 disambiguates between tuple field numbers and positional format arguments.

**Solution**: Use named fields instead:
```rust
// Bad (fails in 2.0)
#[error("error {0} at position {index}", index = 5)]
Bad(String),

// Good
#[error("error {msg} at position {index}")]
Good { msg: String, index: usize },
```

### Issue: Field named `source` not recognized as error source

**Cause**: Field named `source` is auto-detected as error source but you want it as a regular field.

**Solution**: Use `r#source` field name (Rust raw identifier):
```rust
#[derive(Error, Debug)]
#[error("error from {r#source}")]
pub struct MyError {
    r#source: String,  // Not treated as Error::source()
}
```

### Issue: Backtrace not captured or forwarded

**Cause**: Requires Rust nightly 1.73+; stable Rust doesn't support `Backtrace` fields.

**Solution**: Only use `#[backtrace]` on nightly; for stable, manually call `Backtrace::capture()` in constructors or handle errors yourself.

### Issue: `#[error(transparent)]` doesn't forward display of tuple struct

**Cause**: `transparent` requires inner error to implement `Display`; ensure wrapped type is an error type.

**Solution**: Check that the wrapped type implements `std::error::Error`:
```rust
#[derive(Error, Debug)]
#[error(transparent)]
pub struct BadError(String);  // String doesn't impl Error!

#[derive(Error, Debug)]
#[error(transparent)]
pub struct GoodError(#[from] std::io::Error);  // io::Error impls Error ✓
```

### Issue: Error type not serializable with serde

**Cause**: `thiserror` does not auto-implement `serde::Serialize`.

**Solution**: Manually implement or derive for specific fields:
```rust
use serde::{Serialize, Deserialize};

#[derive(Error, Debug, Serialize)]
pub enum Error {
    #[error("error: {0}")]
    Message(String),  // String is serializable
}
```

### Issue: no_std compilation fails

**Cause**: `thiserror` 2.0 requires `std::error::Error` which is only in std.

**Solution**: Use alternative crate for no_std:
```bash
# Option 1
cargo add thiserror-no-std --default-features false

# Option 2 (nightly only)
cargo add thiserror-core --default-features false

# Option 3
cargo add no-std-thiserror --default-features false
```

### Issue: Derive macro not found or doesn't work

**Cause**: Not in direct dependencies or feature not enabled.

**Solution**: Verify `Cargo.toml`:
```toml
[dependencies]
thiserror = "2.0"  # Must be direct dependency, not transitive
```

Run:
```bash
cargo tree | grep thiserror  # Verify it appears
cargo build 2>&1             # Check compiler errors
```

## Version 2.0 Migration from 1.x

### What Changed

1. **Tuple field interpolation**: Cannot mix `{0}` with positional format args; use named fields
2. **Direct dependency required**: Error types must have thiserror as direct dep (not transitive)
3. **New field name escape**: Use `r#source` to have a regular field named `source`

### What Stays the Same

- All `#[error(...)]` syntax
- All `#[from]` and `#[source]` behavior
- Enum and struct support
- Backtrace support (requires nightly 1.73+)
- Transparent error handling

### Migration Steps

1. Update `Cargo.toml`: `thiserror = "2.0"`
2. Run `cargo build` and check for errors about tuple field formatting
3. If found, convert tuple variants to named field structs or use named format parameters
4. Verify crate has `thiserror` in direct dependencies (not only in transitive deps)

## Best Practices for MCP Server Libraries

1. **Always mark error enums as `#[non_exhaustive]`**: Allows adding error variants in patch versions

2. **Use `#[from]` for expected dependencies**: io::Error, serde_json::Error, etc.

3. **Provide context via error variants**: Don't just wrap—add meaningful variants with distinct messages

4. **Document all error variants**: Include in public API docs what each variant means and when it occurs

5. **Avoid mixing transparent with concrete variants**: Either design for full transparency or explicit variants

6. **Consider opaque errors for protocol details**: Use transparent wrapper to hide JSON-RPC internals

7. **Use `#[non_exhaustive]` + error enum for protocol changes**: Safe to extend error types between versions

8. **Test error paths**: Write integration tests for error conditions; verify error messages and source chains

Example for MCP server:
```rust
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum McpError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    #[error("method not found: {0}")]
    MethodNotFound(String),

    #[error("server error")]
    ServerError(#[from] std::io::Error),

    #[error("serialization failed")]
    Serialization(#[from] serde_json::Error),

    #[error("internal error")]
    Internal(String),
}
```
