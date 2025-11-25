# tracing

**Version**: 0.1.41 | **Repository**: https://github.com/tokio-rs/tracing | **Docs**: https://docs.rs/tracing/latest/tracing/

## Installation

Add to `Cargo.toml`:
```toml
[dependencies]
tracing = "0.1"
tracing-subscriber = "0.3"  # Required for most applications to collect trace data
tracing-attributes = "0.1"  # Usually re-exported by tracing, provides #[instrument]
```

For libraries, depend only on `tracing`:
```toml
[dependencies]
tracing = "0.1"
```

**MSRV**: Rust 1.65+ (stable plus 3 previous minor versions supported)

## Important Infos

### What You MUST Know First

1. **Libraries vs Applications**:
   - **Libraries** emit traces using macros but NEVER install a global subscriber
   - **Applications** must install a global subscriber via `tracing_subscriber::fmt::init()` or similar
   - Libraries depend ONLY on `tracing`, not `tracing-subscriber`

2. **Async Context Pitfall - CRITICAL**:
   - **WRONG**: Do NOT hold `span.enter()` guard across `.await` points - it produces incorrect traces
   - **RIGHT**: Use `#[instrument]` attribute on async functions (it handles this correctly)
   - **WRONG**: Manual span creation with `enter()` guard in async context
   - **RIGHT**: Use `Instrument::instrument()` combinator or `#[instrument]` macro

3. **Two Core Abstractions**:
   - **Spans**: Operations with temporal boundaries (start/end times), can be nested, represent scoped work
   - **Events**: Point-in-time occurrences, logged within or outside spans, similar to traditional log records

4. **Global Subscriber Must Be Set Early**: If you set a global default subscriber, do it in `main()` BEFORE any instrumentation code runs

5. **Structured Fields**: Use `key = value` syntax, not formatted strings - enables powerful filtering and structured output

## Where to find more infos

- **Official Docs**: https://docs.rs/tracing/latest/tracing/
- **tracing-subscriber**: https://docs.rs/tracing-subscriber/latest/tracing_subscriber/
- **Tokio Guide**: https://tokio.rs/tokio/topics/tracing
- **Getting Started**: https://www.shuttle.dev/blog/2024/01/09/getting-started-tracing-rust
- **Advanced Guide**: https://www.hamzak.xyz/blog-posts/tracing-in-rust-a-comprehensive-guide
- **Repository**: https://github.com/tokio-rs/tracing
- **Field API**: https://docs.rs/tracing/latest/tracing/field/index.html

## Quick Start

### Application Setup (Minimal)

```rust
use tracing::{info, instrument};
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Must initialize subscriber early!
    tracing_subscriber::fmt::init();

    info!("Application started");
    my_function().await;
}

#[instrument]  // Creates a span automatically
async fn my_function() {
    info!(message = "Inside function", user_id = 42);
    // Span is automatically exited when function returns
}
```

### Library Code

```rust
use tracing::info;

pub fn my_library_function(value: u32) {
    info!(?value, "Processing value");  // ? = Debug format
    // Library does NOT set up subscriber
}
```

### Running with Log Output

```bash
# All spans/events at INFO level and above
RUST_LOG=info cargo run

# Specific crate at DEBUG, others at ERROR
RUST_LOG=my_crate=debug,error cargo run

# Your app at TRACE, suppress hyper at WARN
RUST_LOG=my_app=trace,hyper=warn cargo run
```

## Core Concepts

### Spans
- Represent scoped operations with defined start/end times
- Can be nested, forming a tree hierarchy
- Can be entered and exited multiple times
- Contain fields (key-value pairs) that describe context
- Child spans inherit parent fields (deduplicated by most recent value)
- When created but never entered, still tracked but not "active"

### Events
- Represent instantaneous occurrences (point-in-time diagnostics)
- Must occur within a span context (can be top-level if no span active)
- Always have an associated level: TRACE, DEBUG, INFO, WARN, ERROR
- Contain structured fields like spans do
- Subscribers receive notification and decide what to do (log, export, etc.)

### Subscribers
- Implement the `Subscriber` trait
- Responsible for collecting and processing trace data
- Common: `fmt::Subscriber` logs to stdout/file
- Receive callbacks: `enter()`, `exit()`, `event()`, `new_span()`, `drop_span()`
- Global default set via `tracing::subscriber::set_global_default()`

### Layers
- Part of `tracing-subscriber` composable architecture
- Modular implementations that can be stacked
- Example: `fmt::layer()` formats output, `EnvFilter` filters by level/target
- Stack layers using `tracing_subscriber::registry().with(layer1).with(layer2).init()`

### Fields
- Key-value pairs attached to spans or events
- Can be literal values or references: `span!(user_id = 42, name = "alice")`
- Can be deferred: `span!(request_id = field::Empty)` then `span.record("request_id", id)`
- Special sigils: `?` = Debug format, `%` = Display format, empty = default (Debug)

### Level Filtering
- Events/spans have levels: TRACE (most) < DEBUG < INFO < WARN < ERROR (least)
- Subscribers decide which levels to process
- `EnvFilter` reads `RUST_LOG` environment variable
- Filter by level only or by target/span/field conditions

## API Reference

### Span Creation Macros

| Macro | Signature | Purpose |
|-------|-----------|---------|
| `span!()` | `span!(level, name, field = val, ...)` | Create span at explicit level |
| `trace_span!()` | `trace_span!(name, field = val, ...)` | TRACE level span |
| `debug_span!()` | `debug_span!(name, field = val, ...)` | DEBUG level span |
| `info_span!()` | `info_span!(name, field = val, ...)` | INFO level span |
| `warn_span!()` | `warn_span!(name, field = val, ...)` | WARN level span |
| `error_span!()` | `error_span!(name, field = val, ...)` | ERROR level span |

### Event Logging Macros

| Macro | Signature | Purpose |
|-------|-----------|---------|
| `event!()` | `event!(level, message = "...", field = val, ...)` | Log event at explicit level |
| `trace!()` | `trace!(message = "...", field = val, ...)` | TRACE level event |
| `debug!()` | `debug!(message = "...", field = val, ...)` | DEBUG level event |
| `info!()` | `info!(message = "...", field = val, ...)` | INFO level event |
| `warn!()` | `warn!(message = "...", field = val, ...)` | WARN level event |
| `error!()` | `error!(message = "...", field = val, ...)` | ERROR level event |

### Key `Span` Methods

```rust
// Create and enter in one expression (preferred)
let entered = info_span!("my_op").entered();
// Do work - span is active
// Span exits when `entered` is dropped

// Manual enter/exit (careful with async!)
let span = info_span!("my_op");
let _guard = span.enter();
// Span is active
// _guard dropped = span exits

// Execute closure in span context
span.in_scope(|| {
    // Work here, span is active
});

// Record deferred field value
span.record("field_name", &42);

// Record causality (not temporal nesting)
span.follows_from(&parent_span);

// Get current span
let current = tracing::Span::current();

// Clone and move to another context
let span_clone = span.clone();
```

### Subscriber/Layer Setup (tracing-subscriber)

```rust
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

// Simplest: just format and log to stdout
tracing_subscriber::fmt::init();

// With environment filtering
tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .init();

// Stacking layers (advanced)
tracing_subscriber::registry()
    .with(fmt::layer().compact())        // Format output
    .with(EnvFilter::from_default_env()) // Filter by RUST_LOG
    .with(/* other layers */)
    .init();

// FmtSubscriber customization
tracing_subscriber::fmt()
    .compact()                      // Abbreviated format
    .with_file(true)                // Show file paths
    .with_line_number(true)         // Show line numbers
    .with_thread_ids(true)          // Show thread IDs
    .with_target(false)             // Hide module targets
    .with_env_filter(EnvFilter::from_default_env())
    .init();
```

## Configuration

### Environment Variables

| Variable | Purpose | Example |
|----------|---------|---------|
| `RUST_LOG` | Control which spans/events are recorded | `RUST_LOG=info` or `RUST_LOG=my_crate=debug` |

### EnvFilter Directive Syntax

```bash
# Just a level (applies to all crates)
RUST_LOG=debug

# Level for specific target/crate
RUST_LOG=my_crate=info
RUST_LOG=hyper=warn,tokio=debug

# No level = enable what matches (any level)
RUST_LOG=my_crate::module
RUST_LOG=my_crate::module::function

# Multiple directives
RUST_LOG=my_app=trace,hyper=warn,tokio_tls=info
```

### FmtSubscriber Builder Options

```rust
.compact()                // Minimal format (no timestamps, thread IDs by default)
.pretty()                 // Pretty-printed, multi-line
.json()                   // JSON output (requires `json` feature)
.with_target(bool)        // Include module path
.with_file(bool)          // Include source file path
.with_line_number(bool)   // Include line number
.with_thread_ids(bool)    // Include thread IDs
.with_thread_names(bool)  // Include thread names
.with_ansi(bool)          // ANSI color codes
.with_timer(timer)        // Custom timestamp format
```

## Common Patterns

### Basic Instrumentation Pattern

```rust
#[instrument]  // Automatically creates span named "function_name"
fn do_work(user_id: u32, name: &str) {
    info!("Starting work");
    // ... work ...
    info!("Work complete");
}
```

### Async Function Instrumentation (CORRECT)

```rust
use tracing::instrument;

#[instrument]  // Handles span correctly across await points
async fn fetch_data(url: &str) -> Result<String> {
    info!("Fetching data");
    let result = http_client.get(url).await?;
    info!("Fetch complete");
    Ok(result)
}
```

### Manual Span with Closure (Type-Safe for Async)

```rust
async fn my_async_work() {
    let span = info_span!("operation");

    // Correct: closure runs entirely in span
    span.in_scope(|| {
        info!("In span");
    });

    // Correct: instrument() combinator for async
    async {
        info!("In span");
        some_await().await;
    }.instrument(span).await;
}
```

### Structured Fields - Better Than Formatted Strings

```rust
// BAD: loses structure, harder to filter
info!("User {} logged in from {}", user_id, ip);

// GOOD: structured fields enable rich filtering
info!(user_id, ip_address = %ip, "User logged in");

// With custom field names
info!(
    user = user_id,
    client_ip = %ip,
    session_duration_ms = duration.as_millis() as u64,
    "User login"
);
```

### Skip Arguments in #[instrument]

```rust
struct NonDebugType { /* ... */ }

#[instrument(skip(non_debug_arg))]  // Don't record this argument
async fn my_func(id: u32, non_debug_arg: NonDebugType) {
    // id will be recorded in span, non_debug_arg will not
}

// Skip multiple arguments
#[instrument(skip(conn, cache))]
fn process(id: u32, conn: &Connection, cache: &Cache) {
    // Only id is recorded
}
```

### Custom Span Names and Levels

```rust
#[instrument(
    name = "custom_span_name",
    level = "debug",
    fields(request_id = %uuid::Uuid::new_v4())
)]
async fn handle_request(id: u32) {
    // Span named "custom_span_name" at DEBUG level
}
```

### Record Fields After Creation

```rust
let span = info_span!("request", request_id = field::Empty);
let _enter = span.enter();

// Later, when you know the value
span.record("request_id", &uuid_value);
```

### Debug vs Display Formatting

```rust
let url = "https://example.com";
let count = 42;

// Debug format (using ?)
debug!(?url);           // url = "https://example.com"
debug!(resource = ?url);

// Display format (using %)
info!(%url);            // url = https://example.com
info!(count = %count);  // count = 42

// Default (Debug for complex types)
warn!(count);           // count = 42
```

### Parent-Child Span Relationships

```rust
let parent = info_span!("parent_operation");
let _p = parent.enter();

let child = info_span!("child_operation");
child.follows_from(&parent);  // Causality without temporal nesting
```

### Span in Application Entry Point

```rust
#[tokio::main]
async fn main() {
    // Initialize subscriber FIRST
    tracing_subscriber::fmt::init();

    let root = info_span!("app", version = env!("CARGO_PKG_VERSION"));
    let _enter = root.enter();

    // All code inside runs in root span context
    server_loop().await;
}
```

## CLI Tools

### RUST_LOG Filtering Examples

```bash
# Run binary with INFO level for entire app
RUST_LOG=info cargo run

# TRACE for my_app, ERROR for everything else
RUST_LOG=my_app=trace cargo run

# DEBUG for my_app and my_dependency, WARN for others
RUST_LOG=my_app=debug,my_dependency=debug cargo run

# Verbose: TRACE for my_app, suppress tokio/hyper chatter
RUST_LOG=my_app=trace,tokio=warn,hyper=warn cargo run

# JSON output (if fmt feature enabled with json)
RUST_LOG=info cargo run 2>&1 | jq
```

## Integration Notes

### With tokio

- `tracing` integrates seamlessly with Tokio
- Use `#[instrument]` on async functions created by Tokio tasks
- `tokio-console` can display tracing output in TUI
- No special configuration needed - just use `#[instrument]` for async

### With axum/tower

- Axum middleware can automatically create request spans
- Use `TraceLayer` from `tower-http` crate
- Spans contain request method, path, status code

### With tonic (gRPC)

- Can use `tracing-grpc` integration
- Automatically instruments service methods
- Propagates trace context in gRPC headers

### With databases

- Many database drivers support tracing
- sqlx: built-in tracing support
- tokio-postgres: can be instrumented with `#[instrument]`

### With OpenTelemetry

- Use `tracing-opentelemetry` crate for OTLP export
- Bridges tracing spans to OpenTelemetry format
- Enables distributed tracing across services

### Interop with `log` Crate

- Use `tracing-log` to capture `log` macros as tracing events
- Set feature flag `log` in tracing for dual emission
- Prevents conflicts via careful layer configuration

### Zero-Cost Abstraction Limitation

- **Important**: tracing has measurable overhead even when disabled
- Cannot completely eliminate instrumentation at compile time
- If absolute zero-cost is required, consider `fastrace` crate instead
- For most applications, performance impact of unused debug/trace! calls is negligible

## Troubleshooting

### Spans/Events Not Appearing in Output
- **Check**: Did you call `tracing_subscriber::fmt::init()` or similar?
- **Check**: Is `RUST_LOG` set correctly? Default is ERROR level only
- **Check**: Are you filtering too aggressively with `EnvFilter`?
- **Solution**: Start with `RUST_LOG=debug` to see more

### Incorrect Traces in Async Code
- **Symptom**: Spans appear to overlap or interleave incorrectly
- **Cause**: Holding `span.enter()` guard across `.await` points
- **Solution**: Use `#[instrument]` on async functions instead
- **Solution**: Use `.instrument(span)` combinator for closures

### Global Subscriber Already Set Error
- **Symptom**: `tracing::subscriber::set_global_default(...)` returns error
- **Cause**: `init()` already called elsewhere, or called twice in main
- **Solution**: Only call subscriber setup once in `main()` before any instrumentation
- **Solution**: Use `with_default()` in tests for temporary subscriber

### Infinite Recursion Between log and tracing
- **Symptom**: Logs get duplicated or loop infinitely
- **Cause**: Both `tracing-log` bridge and `log` crate enabled simultaneously
- **Solution**: Either use `tracing` exclusively OR use `log` exclusively
- **Solution**: If bridging, filter to prevent log events from becoming tracing events again

### Performance Issues / High Overhead
- **Symptom**: Application slower when tracing compiled in
- **Cause**: All instrumentation is evaluated even at high filter levels
- **Solution**: Remove unnecessary debug!/trace! from performance-critical code
- **Solution**: Consider conditional compilation: `#[cfg(debug_assertions)]`
- **Note**: This is tracing limitation - consider `fastrace` for true zero-cost disabled state

### Arguments Not Being Recorded
- **Symptom**: Expected fields appear as `<unnamed>`
- **Cause**: Argument type doesn't implement Debug and you used `?` without format specifier
- **Solution**: Use `skip(arg_name)` in `#[instrument]` if type can't be formatted
- **Solution**: Implement Debug or use custom field: `#[instrument(fields(custom_field = "value"))]`

## Best Practices

### For Libraries
- Emit instrumentation using tracing macros throughout
- Only depend on `tracing`, not `tracing-subscriber`
- Use `#[instrument]` on public async functions
- For internal functions, use `debug!()` and `trace!()`
- Don't configure global subscriber in library code
- Use meaningful span names that identify operations

### For Applications
- Initialize subscriber in `main()` before any instrumentation
- Use environment variables for runtime filtering (RUST_LOG)
- Include request/correlation IDs in span fields for debugging
- Use appropriate levels: TRACE=development, DEBUG=detailed, INFO=important
- For async code, always use `#[instrument]` on async functions
- Consider exporting traces to monitoring system (OpenTelemetry)

### General Guidelines
- Use structured fields instead of formatted strings
- Prefer `#[instrument]` over manual span management in async code
- Record enough context to debug issues (user IDs, request IDs, operation types)
- Avoid excessive tracing in tight loops - overhead compounds
- Use `skip()` for large/verbose types
- Use `ret` attribute to log function return values for debugging
- Use `err` attribute to automatically log errors from Result types
- Monitor disk usage if logging to files - implement rotation

### Performance Considerations
- Debug and trace level calls have minimal overhead when filtered out
- Multiple layers/filters add composition overhead but enable flexibility
- Storing span fields requires allocations (especially strings)
- Enabling colors/formatting adds CPU overhead - consider for production
- For latency-critical code, profile before and after adding instrumentation
- Consider sampling high-volume events if tracing overhead becomes problematic

## Context Propagation

### Within Single Application

**Spans automatically propagate context**:
```rust
#[instrument]
async fn parent() {
    // Create child span - automatically nested under parent
    child().await;
}

#[instrument]
async fn child() {
    // Span is automatically a child of parent span
    info!("Child operation");
}
```

**Manual propagation in threads**:
```rust
let span = info_span!("background_work");
std::thread::spawn({
    let span = span.clone();
    move || {
        let _enter = span.enter();
        // Span context active in thread
    }
});
```

### Across Services (Distributed Tracing)

**Without OpenTelemetry** (basic):
- Include request/trace ID in span fields
- Pass ID in HTTP headers between services
- Each service creates new span with same ID

**With OpenTelemetry** (recommended):
```rust
use tracing_opentelemetry::OpenTelemetryLayer;
use opentelemetry::sdk::trace::TracerProvider;

// In main(), set up OpenTelemetry tracer
let tracer = opentelemetry_jaeger::new_pipeline()
    .install_simple()
    .unwrap();

tracing_subscriber::registry()
    .with(OpenTelemetryLayer::new(tracer))
    .init();

// Spans now automatically exported to Jaeger
```

- OpenTelemetry handles automatic propagation in headers
- Multiple services automatically correlated
