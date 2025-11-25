# tracing-appender

**Version**: 0.2.3 | **Repository**: https://github.com/tokio-rs/tracing | **Docs**: https://docs.rs/tracing-appender/0.2.3/tracing_appender/

## Installation

Add to `Cargo.toml`:
```toml
tracing-appender = "0.2"
tracing-subscriber = { version = "0.3", features = ["fmt"] }
tracing = "0.1"
```

Or use cargo CLI:
```bash
cargo add tracing-appender tracing-subscriber tracing
```

## Important Infos

1. **WorkerGuard Must Be Named Variable**: The `WorkerGuard` returned by `non_blocking()` MUST be assigned to a named variable (not `_`). Dropping it immediately removes the guarantee that logs are flushed during program termination or panics.

2. **Blocking by Default**: `RollingFileAppender` implements blocking I/O. For non-blocking writes, wrap it with `non_blocking()`.

3. **Non-Blocking Queue Behavior**: By default, non-blocking writers are "lossy" - they DROP logs when the queue buffer overflows instead of blocking. Use `NonBlockingBuilder` to change this behavior.

4. **No Size-Based Rotation**: Current version only supports time-based rotation (minutely, hourly, daily, never). Size-based rotation is not implemented yet.

5. **Directory Must Exist**: The parent directory should exist before creating the appender. Use `std::fs::create_dir_all()` if needed.

6. **Timestamp Format**: All file timestamps are in UTC using ISO 8601 format (YYYY-MM-DD-HH-MM for minutely, etc.).

## Where to find more infos

- Official Documentation: https://docs.rs/tracing-appender/0.2.3/tracing_appender/
- Rolling Module: https://docs.rs/tracing-appender/0.2.3/tracing_appender/rolling/
- Non-Blocking Module: https://docs.rs/tracing-appender/0.2.3/tracing_appender/non_blocking/
- GitHub Repository: https://github.com/tokio-rs/tracing/tree/master/tracing-appender
- GitHub Issues: https://github.com/tokio-rs/tracing/issues (for size-based rotation requests)

## Quick Start

### Basic Rolling File Appender (Blocking)
```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    // Create hourly rotating file appender
    let file_appender = rolling::hourly("./logs", "app.log");

    // Initialize subscriber with file writer
    fmt()
        .with_writer(file_appender)
        .with_target(true)
        .with_thread_ids(true)
        .init();

    tracing::info!("Application started");
}
```

### Rolling File Appender with Non-Blocking Writer (RECOMMENDED)
```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

fn main() {
    // Create daily rotating file appender
    let file_appender = rolling::daily("./logs", "app.log");

    // Wrap with non-blocking writer to prevent I/O latency
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    // Initialize subscriber
    fmt()
        .with_writer(non_blocking)
        .with_target(true)
        .init();

    tracing::info!("Application started");

    // Important: guard must stay alive until program termination
    drop(guard);
}
```

### Multiple File Appenders with Different Rotation Strategies
```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling::{self, Rotation};

fn main() {
    // Different rotation frequencies for different log types
    let debug_appender = rolling::minutely("./logs", "debug");
    let info_appender = rolling::hourly("./logs", "info");
    let error_appender = rolling::daily("./logs", "errors");

    // Combine appenders
    let combined = debug_appender
        .and(info_appender)
        .and(error_appender);

    let (non_blocking, _guard) = tracing_appender::non_blocking(combined);

    fmt()
        .with_writer(non_blocking)
        .init();
}
```

### Using Builder Pattern for Configuration
```rust
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create directory if it doesn't exist
    std::fs::create_dir_all("./logs")?;

    // Use builder for more control
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("myapp")
        .filename_suffix("log")
        .build("./logs")?;

    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();

    Ok(())
}
```

## Core Concepts

- **RollingFileAppender**: Implements `std::io::Write` and `MakeWriter<'a>`. Creates rotating log files on a fixed schedule. Is blocking.

- **NonBlocking**: Wraps any `Write` implementation and sends writes to a dedicated worker thread via crossbeam-channel. Returns tuple of (NonBlocking, WorkerGuard).

- **WorkerGuard**: Drop guard ensuring buffered logs are flushed on program termination, panics, or graceful shutdown. MUST be bound to a named variable.

- **Rotation**: Enum defining time-based rotation schedules (Minutely, Hourly, Daily, Never). Automatically appends timestamps to filenames.

- **MakeWriter Trait**: Abstraction from tracing-subscriber for creating writers on-demand. Both RollingFileAppender and NonBlocking implement this.

- **Lossy vs Lossless**: When non-blocking buffer overflows, either drops logs (lossy, default) or applies backpressure (blocks senders).

- **Crossbeam-channel**: Multi-producer multi-consumer bounded queue used internally by non-blocking writer for thread-safe log queueing.

## API Reference

### RollingFileAppender

```rust
// Constructor
pub fn new(rotation: Rotation, directory: impl AsRef<Path>, filename_prefix: &str)
    -> io::Result<Self>

// Builder pattern
pub fn builder() -> Builder

// Returns new file handle every rotation period
// Implements Write + MakeWriter<'a> + Send + Sync
```

### Rotation Enum

```rust
pub enum Rotation {
    MINUTELY,  // File: prefix.YYYY-MM-DD-HH-MM
    HOURLY,    // File: prefix.YYYY-MM-DD-HH
    DAILY,     // File: prefix.YYYY-MM-DD
    NEVER,     // File: prefix (no rotation)
}

// Helper functions
pub fn minutely() -> Self
pub fn hourly() -> Self
pub fn daily() -> Self
pub fn never() -> Self
```

### non_blocking()

```rust
pub fn non_blocking<T: Write + Send + 'static>(
    make_writer: T
) -> (NonBlocking, WorkerGuard)

// Returns tuple of:
// - NonBlocking: implements Write + MakeWriter<'a> + Clone + Send + Sync
// - WorkerGuard: drop guard that flushes remaining logs on drop
```

### NonBlockingBuilder

```rust
pub fn builder() -> NonBlockingBuilder

// Configuration methods (chainable):
pub fn buffered_lines_limit(self, limit: usize) -> Self
pub fn lossy(self, lossy: bool) -> Self
pub fn thread_name(self, name: impl Into<String>) -> Self
pub fn finish<T: Write + Send + 'static>(self, make_writer: T)
    -> (NonBlocking, WorkerGuard)
```

### RollingFileAppender::builder()

```rust
pub fn builder() -> Builder

// Builder methods (chainable):
pub fn rotation(self, rotation: Rotation) -> Self
pub fn filename_prefix(self, filename_prefix: impl Into<String>) -> Self
pub fn filename_suffix(self, filename_suffix: impl Into<String>) -> Self
pub fn build(self, directory: impl AsRef<Path>)
    -> io::Result<RollingFileAppender>
```

## Configuration

### Non-Blocking Writer Configuration

| Setting | Default | Purpose |
|---------|---------|---------|
| `buffered_lines_limit()` | 128,000 | Max lines to buffer before overflow behavior triggers |
| `lossy()` | `true` | Drop logs on overflow (false = apply backpressure) |
| `thread_name()` | "tracing-appender" | Name of worker thread for debugging |

### Rolling File Configuration

| Setting | Default | Purpose |
|---------|---------|---------|
| `Rotation::HOURLY` | N/A | Creates new file every hour |
| `Rotation::DAILY` | N/A | Creates new file every day (UTC midnight) |
| `Rotation::MINUTELY` | N/A | Creates new file every minute |
| `Rotation::NEVER` | N/A | Single static file (no rotation) |
| `filename_prefix()` | Required | Prefix added before timestamp in filename |
| `filename_suffix()` | Optional | Suffix added after timestamp (default: empty) |

### File Naming Patterns

```
Rotation::HOURLY + prefix="app" + suffix="log"
  → directory/app.2025-11-24-12.log

Rotation::DAILY + prefix="app" + suffix="log"
  → directory/app.2025-11-24.log

Rotation::MINUTELY + prefix="app" + suffix="log"
  → directory/app.2025-11-24-12-30.log

Rotation::NEVER + prefix="app"
  → directory/app
```

## Common Patterns

### Pattern 1: MCP Server with Daily Rotation
```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

pub fn init_logging(log_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(log_dir)?;

    let file_appender = rolling::daily(log_dir, "mcp-server.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .with_target(true)
        .with_thread_ids(true)
        .with_level(true)
        .init();

    Ok(())
}

// Call in main:
// init_logging("./logs")?;
```

### Pattern 2: Separate Files for Different Log Levels
```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

pub fn init_tiered_logging(log_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(log_dir)?;

    // Hourly rotation for errors
    let error_appender = rolling::hourly(log_dir, "errors");

    // Daily rotation for all logs
    let all_appender = rolling::daily(log_dir, "all");

    let combined = error_appender.and(all_appender);
    let (non_blocking, _guard) = tracing_appender::non_blocking(combined);

    fmt()
        .with_writer(non_blocking)
        .init();

    Ok(())
}
```

### Pattern 3: Non-Blocking with Custom Thread Name
```rust
use tracing_appender::non_blocking::NonBlockingBuilder;
use tracing_appender::rolling;
use tracing_subscriber::fmt;

pub fn init_with_custom_worker(log_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(log_dir)?;

    let file_appender = rolling::daily(log_dir, "app.log");

    // Custom non-blocking configuration
    let (non_blocking, _guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(256_000)  // Larger buffer
        .lossy(false)                    // Block instead of dropping
        .thread_name("custom-logger".to_string())
        .finish(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();

    Ok(())
}
```

### Pattern 4: Builder Pattern for Error Handling
```rust
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt;

pub fn init_with_builder(log_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(log_dir)?;

    // Builder pattern provides Result instead of panicking
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("myapp")
        .filename_suffix("log")
        .build(log_dir)?;

    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();

    Ok(())
}
```

### Pattern 5: Graceful Shutdown with Guard Management
```rust
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling;
use tracing_subscriber::fmt;
use std::sync::{Arc, Mutex};

pub struct LoggerGuard {
    _guard: WorkerGuard,
}

pub fn init_logging(log_dir: &str) -> Result<Arc<Mutex<LoggerGuard>>, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(log_dir)?;

    let file_appender = rolling::daily(log_dir, "app.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    fmt()
        .with_writer(non_blocking)
        .init();

    // Wrap guard to ensure it lives for app lifetime
    Ok(Arc::new(Mutex::new(LoggerGuard { _guard: guard })))
}

// In main:
// let _log_guard = init_logging("./logs")?;
// App runs here, logs flushed when _log_guard drops
```

## CLI Tools

No built-in CLI tools. tracing-appender is a library for programmatic log file management. Use standard Unix tools to manage resulting log files:

```bash
# Monitor active log file
tail -f logs/app.2025-11-24.log

# Search across all rotated logs
grep "ERROR" logs/app.*.log

# Count lines in a specific log
wc -l logs/app.2025-11-24.log

# Archive old logs
gzip logs/app.2025-11-*.log

# Find logs older than 30 days and delete
find logs/ -name "app.*.log" -mtime +30 -delete
```

## Integration Notes

### With tracing-subscriber

tracing-appender integrates seamlessly with tracing-subscriber via the `MakeWriter` trait:

```rust
use tracing_subscriber::fmt;
use tracing_appender::rolling;

let file_appender = rolling::daily("./logs", "app.log");
let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

// Both RollingFileAppender and NonBlocking implement MakeWriter
fmt()
    .with_writer(non_blocking)
    .init();
```

### Dependencies

- **crossbeam-channel** (0.5.5+): Used for thread-safe queue in non-blocking writer
- **thiserror** (1+): Error handling
- **time** (0.3.2+): Timestamp generation with "formatting" and "parsing" features
- **parking_lot** (0.12.1): Optional, provides optimized sync primitives

### Feature Flags

tracing-appender has no public feature flags. The `parking_lot` optional dependency is not exposed as a feature flag but is included by default in some use cases.

### Async Runtime Integration

- Works with **tokio**: Non-blocking writes don't block async code
- Works with **other async runtimes**: Compatible because worker thread is completely independent
- Don't use with stdout/stderr: I/O is already buffered and fast; wrapping adds overhead

### Build System Notes

- Rust Edition: 2018 (fully compatible with 2021 and 2024)
- MSRV: 1.53.0 (but Tokio project supports stable + 3 prior minor versions)
- Cross-platform: Works on Linux, Windows, macOS

## Troubleshooting

### WorkerGuard Not Being Held - Logs Lost on Shutdown
**Symptom**: Final log lines don't appear before program exits
**Cause**: `WorkerGuard` bound to `_` or not bound at all
**Solution**: Bind guard to named variable and ensure it lives for program lifetime
```rust
let (non_blocking, _guard) = tracing_appender::non_blocking(appender);
// NOT: let (non_blocking, _) = ...
```

### Permission Denied Error
**Symptom**: `Os { code: 13, kind: PermissionDenied }`
**Cause**: Directory doesn't have write permissions or doesn't exist
**Solution**:
```rust
std::fs::create_dir_all("./logs")?;  // Create with app permissions
// Or use builder pattern for proper error handling
RollingFileAppender::builder().build("./logs")
    .expect("ensure ./logs exists and is writable")
```

### "No Such File or Directory" Error
**Symptom**: `Os { code: 2, kind: NotFound }`
**Cause**: Parent directory doesn't exist or dangling symlink
**Solution**: Pre-create directory before appender initialization
```rust
std::fs::create_dir_all(log_dir)?;
let appender = rolling::daily(log_dir, "app.log");
```

### Logs Being Dropped (Non-Blocking)
**Symptom**: High-frequency logging shows missing lines
**Cause**: Buffer overflow with lossy mode (default)
**Solution**: Increase buffer or switch to lossless mode
```rust
let (non_blocking, _guard) = NonBlockingBuilder::default()
    .buffered_lines_limit(512_000)  // Increase from 128_000
    .lossy(false)                    // Block senders instead of dropping
    .finish(appender);
```

### File Stays Open Between Rotations
**Symptom**: File system shows old log file with modification time after rotation time
**Cause**: Normal behavior; OS keeps file open until closed
**Solution**: No action needed; old file is only written when OS flushes buffer

### Very High CPU Usage with Non-Blocking
**Symptom**: Unexpected CPU spike from worker thread
**Cause**: Worker thread spinning due to high log volume or slow I/O
**Solution**: Add explicit thread sleep or use filesystem with better performance (not tmpfs)

### Integration with Structured Logging Layers
**Symptom**: Can't combine with other tracing-subscriber layers
**Cause**: Using wrong composition pattern
**Solution**: Use `.and()` for combining multiple appenders OR layer architecture:
```rust
let file_appender = rolling::daily("./logs", "app.log");
let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

// Option 1: Multiple appenders in one fmt layer
fmt().with_writer(non_blocking.and(io::stdout())).init();

// Option 2: Multiple layers with registry
use tracing_subscriber::layer::SubscriberExt;
let file_layer = fmt::layer().with_writer(non_blocking);
let stdout_layer = fmt::layer().with_writer(io::stdout());
let subscriber = tracing_subscriber::registry()
    .with(file_layer)
    .with(stdout_layer);
tracing::subscriber::set_default(subscriber);
```

### Timestamp Format Not UTC
**Issue**: All timestamps are in UTC; no local time option in standard tracing-appender
**Workaround**: Use `tracing-appender-localtime` crate as alternative or format logs in subscriber layer

### No Size-Based Rotation
**Limitation**: Version 0.2.3 only supports time-based rotation
**Workaround**: Use `tracing-appender-plus` or `tracing-rolling-file` crates for size-based rotation, or implement manual file management
