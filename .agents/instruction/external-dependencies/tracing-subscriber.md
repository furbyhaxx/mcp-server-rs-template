# tracing-subscriber

**Version**: 0.3.20 | **Repository**: https://github.com/tokio-rs/tracing | **Docs**: https://docs.rs/tracing-subscriber/0.3.20

## Installation

Add to `Cargo.toml`:
```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt", "json"] }
tracing-appender = "0.2"  # For file rotation (optional)
```

Essential features:
- `fmt` - Formatted output (enabled by default)
- `registry` - Span storage for layer composition (enabled by default)
- `env-filter` - Environment-based filtering like `env_logger`
- `json` - Structured JSON output for production
- `local-time` - Timestamps via `time` crate

Minimum Rust version: 1.65+

## Important Infos

1. **Architecture**: `tracing-subscriber` provides composable `Layer`s that stack on top of a `Registry`. The `Registry` stores span data; layers observe and process it. This is NOT a monolithic subscriber but a composition system.

2. **Subscriber vs Layer**:
   - `Subscriber` - Complete implementation (rare to create)
   - `Layer` - Composable fragment (what you typically use)

3. **Initialization Pattern**: Always use `.init()` or `.try_init()` to set the global default subscriber early in `main()`. Once set, tracing calls work without passing the subscriber around.

4. **Type System**: Composing layers creates deeply nested types (e.g., `Layered<fmt::Layer, Layered<EnvFilter, Registry>>`). Use `.boxed()` when returning different layer types to enable type erasure.

5. **Non-Blocking I/O**: `tracing-appender` enables asynchronous file writes without blocking application threads. Always pair with `WorkerGuard` to flush on shutdown.

6. **Registry Requirement**: Custom layers that need span context must be constrained with `LookupSpan` to work with `Registry`.

## Where to find more infos

- **Official Docs**: https://docs.rs/tracing-subscriber/0.3.20
- **Layer Trait**: https://docs.rs/tracing-subscriber/0.3.20/tracing_subscriber/layer
- **Filter Module**: https://docs.rs/tracing-subscriber/0.3.20/tracing_subscriber/filter
- **Format Module**: https://docs.rs/tracing-subscriber/0.3.20/tracing_subscriber/fmt/format
- **Registry Pattern**: https://docs.rs/tracing-subscriber/0.3.20/tracing_subscriber/registry
- **EnvFilter**: https://docs.rs/tracing-subscriber/0.3.20/tracing_subscriber/filter/struct.EnvFilter.html
- **tracing-appender**: https://docs.rs/tracing-appender/0.2.3
- **Tokio Tracing Guide**: https://tokio.rs/tokio/topics/tracing

## Quick Start

### Minimal Setup
```rust
use tracing_subscriber::prelude::*;

fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::filter::EnvFilter::from_default_env())
        .init();

    tracing::info!("Application started");
}
```

### Console + File + JSON
```rust
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use std::fs::File;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Stdout layer (human-readable)
    let stdout_layer = fmt::layer()
        .pretty()
        .with_level(true)
        .with_target(true);

    // File layer (compact)
    let file = File::create("app.log")?;
    let file_layer = fmt::layer()
        .compact()
        .with_writer(Arc::new(file));

    // JSON layer (production)
    let json_file = File::create("app.json")?;
    let json_layer = fmt::layer()
        .json()
        .with_writer(Arc::new(json_file));

    tracing_subscriber::registry()
        .with(stdout_layer)
        .with(file_layer)
        .with(json_layer)
        .with(EnvFilter::from_default_env())
        .init();

    Ok(())
}
```

### With Filtering
```rust
use tracing_subscriber::{filter::EnvFilter, fmt, prelude::*};

fn main() {
    // RUST_LOG=debug sets global filter
    // RUST_LOG=my_crate=trace,tokio=info for per-target control
    let filter = EnvFilter::from_default_env()
        .add_directive("tokio::net=debug".parse().unwrap());

    tracing_subscriber::registry()
        .with(fmt::layer().pretty())
        .with(filter)
        .init();
}
```

## Core Concepts

### Layer Trait
- Represents a composable piece of subscriber behavior
- Observes events and spans but does not assign IDs
- Must stack on a `Subscriber` (typically `Registry`) to function
- Implements `on_event()`, `on_new_span()`, `on_enter()`, `on_exit()`, `on_close()` hooks

### Registry
- Core `Subscriber` that stores per-span data
- Provides span context to layers via `LookupSpan` trait
- Layers query it to access span information during event processing
- Always used as the root in modern tracing-subscriber code

### Filter Trait
- Controls which spans/events reach a layer
- Two types: static (metadata-based) and dynamic (context-aware)
- Can filter globally or per-layer
- Examples: `EnvFilter`, `LevelFilter`, `FilterFn`, `DynFilterFn`

### SubscriberExt & SubscriberInitExt Traits
- `SubscriberExt::with()` - Adds a layer to a subscriber
- `SubscriberInitExt::init()` - Sets global default (panics on failure)
- `SubscriberInitExt::try_init()` - Sets global default (returns Result)
- `SubscriberInitExt::set_default()` - Scoped override with guard

### Layered Type
- Result of composing layers: `Layered<Layer, Subscriber>`
- Implements `Subscriber` trait
- Composable (you can stack `Layered<L2, Layered<L1, S>>`)
- Type can be very long; use `.boxed()` to erase

### LookupSpan Trait
- Allows layers to query span context from the registry
- Required constraint for custom layers: `L: Layer<S> where S: for<'a> LookupSpan<'a>`
- Enables accessing span names, fields, parent relationships

## API Reference

### Registry Creation
```rust
tracing_subscriber::registry()  // Create root registry
```

### Subscriber Composition
```rust
registry()
    .with(layer)
    .with(filter)
    .init()              // Set global (panics on error)
    .try_init()          // Set global (returns Result)
    .set_default()       // Scoped override (guard)
```

### Fmt Layer Creation
```rust
fmt::layer()                        // Default subscriber
fmt::layer().compact()              // Shorter single-line output
fmt::layer().pretty()               // Multi-line human-readable
fmt::layer().json()                 // Newline-delimited JSON
fmt::fmt()                          // Shorthand for fmt::layer()
fmt::Subscriber::builder()          // Full builder API (no registry)
```

### Fmt Layer Configuration
```rust
layer
    .with_level(bool)               // Include log level
    .with_target(bool)              // Include event target
    .with_thread_ids(bool)          // Include thread ID
    .with_thread_names(bool)        // Include thread name
    .with_file(bool)                // Include file name (debug only)
    .with_line_number(bool)         // Include line number (debug only)
    .with_ansi(bool)                // ANSI color output (default true)
    .with_writer(W)                 // Output destination (impl Write)
    .with_span_list(bool)           // Include active spans in events
    .pretty()                       // Multi-line format
    .compact()                      // Compact single-line format
    .json()                         // JSON format
```

### Filter Configuration
```rust
EnvFilter::from_default_env()           // Read RUST_LOG
EnvFilter::from_env("MY_LOG_LEVEL")     // Read custom var
EnvFilter::try_new("debug")             // Parse directives
EnvFilter::new("crate=info")            // Parse with default
builder()                               // Builder pattern

filter_fn(|meta| {                      // Static (metadata only)
    meta.name() == "important"
})

dynamic_filter_fn(|span, ctx| {         // Dynamic (span context)
    span.name() == "transaction"
})
```

### Prelude Imports
```rust
use tracing_subscriber::prelude::*;  // Gets SubscriberExt, SubscriberInitExt
```

### Time Formatting
```rust
fmt::time::SystemTime      // Wall-clock time
fmt::time::Uptime          // Elapsed since start
fmt::time::time()          // Shorthand for SystemTime
fmt::time::uptime()        // Shorthand for Uptime
.with_timer(custom_time)   // Custom time provider
```

### JSON Formatter Options
```rust
fmt::layer()
    .json()
    .flatten_event(true)              // Flatten event into root object
    .with_current_span(true)          // Include current span
    .with_span_list(true)             // Include all active spans
    .with_writer(file)
```

### Writer Types
```rust
std::io::Stdout                       // Default (write!(io::stdout()))
std::fs::File                         // Write to file
Arc<File>                             // Shared file (use in multiple layers)
std::io::Sink                         // Discard output (no_std)
MakeWriter<F>                         // Custom writer factory
NonBlocking (tracing-appender)        // Async non-blocking writer
```

## Configuration

### Environment Variables
```bash
RUST_LOG=debug                          # Global debug level
RUST_LOG=my_crate=trace                 # Crate-specific
RUST_LOG=my_crate=trace,tokio=info      # Multiple targets
RUST_LOG=crate::module=debug            # Module-specific
RUST_LOG=[span_name]=debug              # Span-specific
RUST_LOG=[span{field=value}]=debug      # Span with field matcher
```

### Feature Flags Explained

| Feature | Purpose | Default | Notes |
|---------|---------|---------|-------|
| `std` | Standard library support | Yes | Disable for `no_std` |
| `alloc` | Allocator support | Yes | Needed for `Vec`, `String` |
| `fmt` | Formatted output subscriber | Yes | Core logging functionality |
| `registry` | Span data storage | Yes | Foundation for layer composition |
| `env-filter` | Environment variable filtering | No | Highly recommended for production |
| `json` | JSON output formatting | No | Enable for structured logging |
| `local-time` | `time` crate timestamps | No | Better than SystemTime |
| `parking_lot` | Better RwLock performance | No | Marginal improvement |
| `ansi` | ANSI color support | No | Automatic on tty |

### Recommended Feature Sets

**Minimal**:
```toml
tracing-subscriber = "0.3"  # fmt, registry, std, alloc only
```

**Standard Production**:
```toml
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
```

**Full Featured**:
```toml
tracing-subscriber = { version = "0.3", features = ["env-filter", "json", "local-time", "parking_lot"] }
```

**Embedded/no_std**:
```toml
tracing-subscriber = { version = "0.3", default-features = false, features = ["alloc"] }
```

## Common Patterns

### Pattern 1: Development (Human Readable) + Production (JSON)

```rust
use tracing_subscriber::{fmt, prelude::*, EnvFilter, filter::FilterExt};
use std::fs::File;
use std::sync::Arc;

fn setup_logging() -> Result<(), Box<dyn std::error::Error>> {
    let env = std::env::var("RUST_ENV").unwrap_or_else(|_| "development".into());

    let fmt_layer = fmt::layer()
        .pretty()
        .with_level(true)
        .with_target(true);

    match env.as_str() {
        "production" => {
            let file = File::create("/var/log/app.json")?;
            let json_layer = fmt::layer()
                .json()
                .with_writer(Arc::new(file));

            tracing_subscriber::registry()
                .with(json_layer)
                .with(EnvFilter::from_default_env())
                .init();
        }
        _ => {
            tracing_subscriber::registry()
                .with(fmt_layer)
                .with(EnvFilter::from_default_env())
                .init();
        }
    }

    Ok(())
}
```

### Pattern 2: Multiple File Outputs with Filtering

```rust
use tracing_subscriber::{fmt, prelude::*, filter::EnvFilter};
use std::fs::File;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let debug_file = File::create("debug.log")?;
    let error_file = File::create("errors.log")?;

    let debug_layer = fmt::layer()
        .with_writer(Arc::new(debug_file))
        .compact()
        .with_filter(EnvFilter::new("debug"));

    let error_layer = fmt::layer()
        .with_writer(Arc::new(error_file))
        .with_filter(EnvFilter::new("error"));

    tracing_subscriber::registry()
        .with(debug_layer)
        .with(error_layer)
        .init();

    Ok(())
}
```

### Pattern 3: Runtime Layer Toggle

```rust
use tracing_subscriber::{fmt, prelude::*, filter::EnvFilter};
use std::fs::File;
use std::sync::Arc;

fn setup_with_file(enable_file: bool) {
    let stdout = fmt::layer().pretty();

    let file_layer: Option<fmt::Layer<_>> = if enable_file {
        Some(fmt::layer().compact())
    } else {
        None
    };

    tracing_subscriber::registry()
        .with(stdout)
        .with(file_layer)
        .with(EnvFilter::from_default_env())
        .init();
}
```

### Pattern 4: Conditional Layer Types via Boxing

```rust
use tracing_subscriber::{fmt, prelude::*, filter::EnvFilter};
use std::fs::File;
use std::sync::Arc;

fn setup_logging(format: &str) -> Result<(), Box<dyn std::error::Error>> {
    let log_file = File::create("app.log")?;

    let layer: Box<dyn tracing_subscriber::Layer<_> + Send + Sync> =
        match format {
            "json" => Box::new(
                fmt::layer()
                    .json()
                    .with_writer(Arc::new(log_file))
            ),
            "pretty" => Box::new(
                fmt::layer()
                    .pretty()
                    .with_writer(Arc::new(log_file))
            ),
            _ => Box::new(
                fmt::layer()
                    .compact()
                    .with_writer(Arc::new(log_file))
            ),
        };

    tracing_subscriber::registry()
        .with(layer)
        .with(EnvFilter::from_default_env())
        .init();

    Ok(())
}
```

### Pattern 5: JSON with tracing-appender (File Rotation)

```rust
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use tracing_appender::non_blocking;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create hourly rotating file appender
    let file_appender = tracing_appender::rolling::hourly("./logs", "app.log");
    let (non_blocking, guard) = non_blocking(file_appender);

    let json_layer = fmt::layer()
        .json()
        .with_writer(non_blocking);

    let console_layer = fmt::layer().pretty();

    tracing_subscriber::registry()
        .with(json_layer)
        .with(console_layer)
        .with(EnvFilter::from_default_env())
        .init();

    // Keep guard alive for proper shutdown
    drop(guard);
    Ok(())
}
```

### Pattern 6: Custom Per-Span Filtering

```rust
use tracing_subscriber::{fmt, prelude::*, filter::FilterExt};

fn main() {
    let level_filter = tracing_subscriber::filter::LevelFilter::INFO;

    let important_filter = tracing_subscriber::filter::filter_fn(|meta| {
        // Only log spans/events marked as important
        meta.target().contains("critical") || meta.name() == "transaction"
    });

    let combined_filter = level_filter.and(important_filter);

    tracing_subscriber::registry()
        .with(fmt::layer().with_filter(combined_filter))
        .init();
}
```

### Pattern 7: Span Field Filtering

```rust
use tracing_subscriber::{filter::EnvFilter, fmt, prelude::*};

fn main() {
    // Only log spans where user_id=123
    // RUST_LOG="[user_span{user_id=123}]=debug"
    let filter = EnvFilter::try_new("[user_span{user_id=123}]=debug")
        .expect("failed to parse filter");

    tracing_subscriber::registry()
        .with(fmt::layer().with_filter(filter))
        .init();
}
```

### Pattern 8: Scoped Default for Testing

```rust
#[cfg(test)]
mod tests {
    use tracing_subscriber::prelude::*;

    #[test]
    fn test_with_tracing() {
        let guard = tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .set_default();

        // Tracing works in this scope
        tracing::info!("test message");

        // Guard dropped at end of test, restores old default
    }
}
```

## CLI Tools

`tracing-subscriber` provides no CLI tools. It's a library for programmatic configuration.

Use `RUST_LOG` environment variable to control filtering at runtime (no recompile needed).

## Integration Notes

### With tracing-appender
```rust
use tracing_appender::non_blocking;
use tracing_subscriber::{fmt, prelude::*};

let file_appender = tracing_appender::rolling::daily("./logs", "app.log");
let (non_blocking, guard) = non_blocking(file_appender);

tracing_subscriber::registry()
    .with(fmt::layer().json().with_writer(non_blocking))
    .init();

// Keep guard alive
std::mem::forget(guard);
```

### With tokio Runtime
Works automatically with `tokio::main`. Tracing captures async task boundaries and is async-aware.

```rust
#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Tracing works across await points
}
```

### With Custom Layers
Implement `Layer<S>` trait:
```rust
use tracing_subscriber::Layer;
use tracing::Subscriber;

struct MyLayer;

impl<S> Layer<S> for MyLayer
where
    S: Subscriber,
{
    fn on_event(&self, event: &tracing::Event<'_>, ctx: tracing_subscriber::layer::Context<'_, S>) {
        // Process event
    }
}
```

### Build System Integration
No special build integration needed. Use `cargo add tracing-subscriber` with desired features.

Feature flags are compile-time only; all features are optional.

### Compatibility Notes
- Works with `no_std` when allocator available (disable `std` feature)
- Compatible with `log` crate when `tracing-log` bridge is used
- Minimal dependencies by default; optional features add minimal overhead
- Zero-cost abstractions for disabled filters/layers

## Troubleshooting

### Issue: Logging not appearing
**Check**:
1. Call `.init()` or `.try_init()` in `main()` before logging
2. Set `RUST_LOG=debug` (or appropriate level)
3. Ensure layer is added with `.with(layer)`
4. Verify `fmt` feature is enabled

### Issue: Type is too complex to return
**Solution**: Use `.boxed()` to erase layer type
```rust
let layer: Box<dyn Layer<_> + Send + Sync> = fmt::layer().boxed();
```

### Issue: Panics on `.init()` because subscriber already set
**Solution**: Use `.try_init()` instead or call it only once in `main()`
```rust
let _ = tracing_subscriber::registry()
    .with(fmt::layer())
    .try_init();  // Returns Err if already initialized
```

### Issue: File not written before program exits
**Solution**: Use `tracing-appender` with `WorkerGuard` and keep it alive:
```rust
let (non_blocking, guard) = non_blocking(file_appender);
tracing_subscriber::registry()
    .with(fmt::layer().with_writer(non_blocking))
    .init();
// Keep guard alive until shutdown
std::mem::forget(guard);
```

### Issue: Custom layer can't access span context
**Solution**: Add `LookupSpan` constraint:
```rust
impl<S> Layer<S> for MyLayer
where
    S: Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    // Now can use ctx.span()
}
```

### Issue: JSON output is not pretty-printed
**Note**: JSON format is intentionally newline-delimited (one JSON object per line) for streaming parsers. Don't pretty-print JSON in logs.

### Issue: Performance concern with heavy filtering
**Solution**: Use static `filter_fn` instead of `dynamic_filter_fn` when possible:
```rust
// Fast: only looks at metadata
filter_fn(|meta| meta.level() <= &Level::INFO)

// Slower: evaluates on every event
dynamic_filter_fn(|span, ctx| { /* ... */ })
```

### Issue: Spans not appearing in JSON output
**Ensure**:
1. Use `Registry` as root subscriber
2. Enable `with_current_span()` on JSON formatter (default true)
3. Spans must be entered with `_span.enter()` or `#[tracing::instrument]`

### Issue: Very verbose output from dependencies
**Solution**: Configure per-crate log levels:
```bash
RUST_LOG="my_crate=debug,tokio=warn,hyper=error"
```

### Issue: Timestamp format wrong
**Solution**: Use `with_timer()` to customize:
```rust
use tracing_subscriber::fmt::time::SystemTime;

fmt::layer()
    .with_timer(SystemTime::default())
    .with_writer(std::io::stdout)
```

For timezone support, enable `local-time` feature and use `time` crate providers.

### Issue: ANSI colors not working
**Note**: Colors only appear on TTY. To force:
```rust
fmt::layer().with_ansi(true)  // Force colors
fmt::layer().with_ansi(false) // Force no colors
```

### Issue: Layer composition type signature is unreadable
**Common pattern**: Define type aliases
```rust
type AppSubscriber = (
    fmt::Layer<Registry>,
    EnvFilter,
);

let subscriber: AppSubscriber = (fmt::layer(), EnvFilter::from_default_env());
```

Or use boxing to avoid complex types:
```rust
let subscriber: Box<dyn Subscriber + Send + Sync> = Box::new(
    registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
);
```

