# Tokio

**Version**: 1.48.x | **Repository**: https://github.com/tokio-rs/tokio | **Docs**: https://tokio.rs/ | **API Docs**: https://docs.rs/tokio/latest/

Tokio is an asynchronous runtime for Rust that provides everything needed to build async IO applications: multi-threaded scheduler, async standard library APIs, networking primitives, timers, signals, and synchronization utilities.

## Installation

Add to `Cargo.toml`:

```toml
[dependencies]
tokio = { version = "1.48", features = ["rt-multi-thread", "macros", "net", "sync", "io-util"] }
```

For MCP servers specifically (handles multiple transports, stdio, TCP):

```toml
[dependencies]
tokio = { version = "1.48", features = ["rt-multi-thread", "macros", "net", "sync", "io-util", "io-std", "signal", "time"] }
```

Full feature set (for development):

```toml
[dependencies]
tokio = { version = "1.48", features = ["full"] }
```

## Critical Prerequisites

1. **Rust 1.71+** required (Tokio's MSRV)
2. **This is event-driven non-blocking I/O** - Blocking operations in async code cause stalls and timeouts
3. **Single runtime per process** - Multiple runtimes are possible but rarely needed
4. **Async/await is required** - Code must use `async fn`, `.await`, and async library functions

## Quick Start

### Basic Setup with #[tokio::main] Macro

```rust
#[tokio::main]
async fn main() {
    println!("Running on Tokio runtime!");
}
```

Requires `macros` feature. Expands to:

```rust
fn main() {
    tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(async {
            // your async code here
        })
}
```

### Spawning Concurrent Tasks

```rust
#[tokio::main]
async fn main() {
    let task1 = tokio::spawn(async {
        println!("Task 1");
    });

    let task2 = tokio::spawn(async {
        println!("Task 2");
    });

    // Wait for both to complete
    let _ = tokio::join!(task1, task2);
}
```

### Custom Runtime Configuration

```rust
use tokio::runtime::Runtime;

fn main() -> std::io::Result<()> {
    let rt = Runtime::new()?;

    rt.block_on(async {
        // async code runs here
        println!("Hello from custom runtime!");
    });

    Ok(())
}
```

### Fine-Grained Runtime Control

```rust
use tokio::runtime;

fn main() -> std::io::Result<()> {
    let rt = runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .thread_name("my-worker")
        .enable_all()
        .build()?;

    rt.block_on(async {
        // async code
    });

    Ok(())
}
```

## Feature Flags (Token-Efficient Reference)

| Flag | Purpose | MCP Server | Notes |
|------|---------|-----------|-------|
| **rt** | Current-thread scheduler | Optional | Single-threaded only; skip for servers |
| **rt-multi-thread** | Multi-threaded scheduler | **Required** | Work-stealing across CPU cores; default choice |
| **macros** | `#[tokio::main]` macro | **Required** | `#[tokio::main(flavor = "multi_thread")]` by default |
| **net** | TCP/UDP/Unix sockets | **Required** | `TcpListener`, `TcpStream`, `UdpSocket` |
| **sync** | Channels, mutexes, barriers | **Required** | `mpsc`, `oneshot`, `broadcast`, `Mutex` |
| **io-util** | IO extension traits | **Required** | `AsyncRead`, `AsyncWrite`, buffering |
| **io-std** | stdin/stdout/stderr | **Recommended** | For stdio-based MCP servers |
| **time** | Timers and timeouts | **Recommended** | `sleep`, `timeout`, `interval` |
| **signal** | OS signal handling | **Recommended** | `ctrl_c()`, Unix signals, SIGTERM |
| **fs** | File operations | Optional | Async file operations |
| **process** | Child processes | Optional | `Command`, subprocess management |
| **parking_lot** | Better mutex impl | Optional | Smaller binary, faster sync primitives |
| **test-util** | Testing utilities | Development | `task::block_in_place`, `#[tokio::test]` |
| **full** | All public APIs | Development | Use for exploration; pin specific features for release |

## Core Concepts

### What is Async?

- **Not** automatic parallelism; tasks run sequentially within a single OS thread
- **Cooperative**: Only switches at `.await` points (not preempted mid-computation)
- **Efficient**: Thousands of concurrent tasks in memory and CPU-bound overhead
- **Futures**: Lazy values that don't execute until polled by the runtime

### The Tokio Runtime

- **Multi-threaded scheduler** (default): One worker thread per CPU core, work-stealing between threads
- **Current-thread scheduler**: Single-threaded executor, suitable for single-threaded environments
- **IO driver**: Efficient polling of OS events using epoll (Linux), kqueue (macOS), IOCP (Windows)
- **Timer driver**: Efficient timer management integrated with IO driver

### Task Model

- **Task**: An async computation that can be spawned with `tokio::spawn()`
- **JoinHandle**: Returned by spawn, allows awaiting the result and aborting the task
- **Cancellation**: Awaiting `JoinHandle::abort()` signals the task to stop at the next `.await`
- **Non-Send tasks**: Use `spawn_local()` inside a `LocalSet` for thread-local state

### Async Functions are State Machines

```rust
async fn example() -> i32 {
    some_async_call().await;  // State 0
    another_async_call().await; // State 1
    42
}
```

The compiler transforms this into a state machine with a variant for each `.await` point. Each `poll()` call executes until the next `.await`, then returns `Poll::Pending` and saves state.

## API Reference: Task Management

### `tokio::spawn(future) -> JoinHandle<T>`

Spawns a new task on the runtime. Returns immediately with a `JoinHandle` to await the result.

```rust
let handle = tokio::spawn(async {
    // runs concurrently
    42
});

let result: Result<i32, _> = handle.await; // waits for completion
```

**Key points**: Task panics don't crash the program; await the handle to get the `JoinError`. Requires `Send + 'static` bounds.

### `tokio::task::spawn_blocking(fn) -> JoinHandle<T>`

Runs blocking code on a dedicated thread pool without blocking the async runtime.

```rust
let result = tokio::task::spawn_blocking(|| {
    // CPU-intensive or blocking IO
    std::thread::sleep(Duration::from_secs(1));
    42
}).await?;
```

**Use when**: Reading files synchronously, computing hashes, calling blocking C FFI. **Don't use**: For async-friendly operations.

### `tokio::task::block_in_place(fn) -> T` (Multi-threaded runtime only)

Transitions current worker thread to blocking mode, freeing it for other tasks.

```rust
tokio::task::block_in_place(|| {
    std::fs::read_to_string("file.txt")
})?;
```

**Advantages**: Fewer thread pool threads needed. **Limitations**: Only works with `rt-multi-thread`, not `current_thread`.

### `tokio::join!(future1, future2, ...)`

Awaits multiple futures in parallel, returning a tuple of results when all complete.

```rust
let (r1, r2) = tokio::join!(task1, task2);
```

**Equivalent to**: `futures::future::join_all()` but works without external crates.

### `tokio::select!(pattern1 = future1 => handler1, ...)`

Multiplexes multiple futures, executing the handler of the first future to complete.

```rust
tokio::select! {
    val = receiver1.recv() => println!("From ch1: {}", val),
    val = receiver2.recv() => println!("From ch2: {}", val),
}
```

**Key**: Other branches are dropped (cancelled) when one completes. Up to 64 branches.

### `tokio::time::sleep(Duration)`

Asynchronously sleep without blocking the thread.

```rust
tokio::time::sleep(Duration::from_secs(1)).await;
```

### `tokio::time::timeout(Duration, future) -> Result<T, TimeoutError>`

Wraps a future with a timeout.

```rust
match tokio::time::timeout(Duration::from_secs(5), some_operation()).await {
    Ok(result) => println!("Done: {:?}", result),
    Err(_) => println!("Timed out"),
}
```

## API Reference: Synchronization Primitives

### MPSC Channel (Many Producers, Single Consumer)

For streaming messages from multiple tasks to one receiver.

```rust
let (tx, mut rx) = tokio::sync::mpsc::channel(100); // 100 = capacity

// Sender (can clone)
let tx_clone = tx.clone();
tokio::spawn(async move {
    tx_clone.send("hello").await.ok();
});

// Receiver
while let Some(msg) = rx.recv().await {
    println!("Got: {}", msg);
}
```

**Capacity matters**: Exceeding capacity causes the sender to wait (backpressure). Use bounded channels.

**Unbounded variant**: `tokio::sync::mpsc::unbounded_channel()` - no capacity limit but risks memory bloat.

### Oneshot Channel (One Message)

For sending a single result from one task to another.

```rust
let (tx, rx) = tokio::sync::oneshot::channel();

tokio::spawn(async move {
    let result = compute_something().await;
    tx.send(result).ok(); // Fails silently if receiver dropped
});

match rx.await {
    Ok(result) => println!("Got: {:?}", result),
    Err(_) => println!("Sender dropped without sending"),
}
```

### Broadcast Channel (Many Producers, Many Consumers)

For broadcasting the same message to all subscribers.

```rust
let (tx, _) = tokio::sync::broadcast::channel(100);

// Subscriber 1
let mut rx1 = tx.subscribe();
tokio::spawn(async move {
    while let Ok(msg) = rx1.recv().await {
        println!("Sub1: {}", msg);
    }
});

// Subscriber 2
let mut rx2 = tx.subscribe();
tokio::spawn(async move {
    while let Ok(msg) = rx2.recv().await {
        println!("Sub2: {}", msg);
    }
});

// Broadcast
tx.send("hello").ok();
```

**Important**: Subscribers may miss messages if the buffer fills. Use `watch` for config broadcasts (only keeps last value).

### Watch Channel (Configuration Changes)

Broadcasts only the latest value to all subscribers; older values are dropped.

```rust
let (tx, mut rx) = tokio::sync::watch::channel(0);

tokio::spawn(async move {
    for i in 1..=10 {
        tx.send(i).ok();
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
});

while rx.changed().await.is_ok() {
    println!("Value changed to: {}", *rx.borrow());
}
```

**Use for**: Config reloads, state updates where only the latest matters.

### Mutex (Async-Safe Mutual Exclusion)

Never use `std::sync::Mutex` across `.await` points - it will deadlock.

```rust
let counter = Arc::new(tokio::sync::Mutex::new(0));

for i in 0..10 {
    let counter = Arc::clone(&counter);
    tokio::spawn(async move {
        let mut num = counter.lock().await; // await here!
        *num += 1;
    });
}
```

**Difference from std::sync::Mutex**: Doesn't block the OS thread; other tasks can run.

### RwLock (Reader-Writer Lock)

Multiple readers, exclusive writer access.

```rust
let data = Arc::new(tokio::sync::RwLock::new(0));

// Readers (can overlap)
let data_clone = Arc::clone(&data);
tokio::spawn(async move {
    let val = data_clone.read().await;
    println!("Read: {}", *val);
});

// Writer (exclusive)
let data_clone = Arc::clone(&data);
tokio::spawn(async move {
    let mut val = data_clone.write().await;
    *val = 42;
});
```

### Notify (Lightweight Wake-up)

Notifies tasks that an event occurred without data.

```rust
let notify = Arc::new(tokio::sync::Notify::new());

let notify_clone = Arc::clone(&notify);
tokio::spawn(async move {
    println!("Waiting...");
    notify_clone.notified().await;
    println!("Notified!");
});

tokio::spawn(async move {
    tokio::time::sleep(Duration::from_secs(1)).await;
    notify.notify_one(); // Wake one waiter
});
```

**`notify_waiters()`** wakes all waiters instead of one.

### Barrier (Synchronization Checkpoint)

Waits for N tasks to reach a checkpoint before proceeding.

```rust
let barrier = Arc::new(tokio::sync::Barrier::new(3));

for i in 0..3 {
    let barrier = Arc::clone(&barrier);
    tokio::spawn(async move {
        println!("Task {} waiting", i);
        barrier.wait().await;
        println!("Task {} proceeding", i);
    });
}
```

### Semaphore (Permit-Based Access Control)

Limits concurrent access to a resource.

```rust
let semaphore = Arc::new(tokio::sync::Semaphore::new(2)); // 2 permits

for i in 0..5 {
    let sem = Arc::clone(&semaphore);
    tokio::spawn(async move {
        let _permit = sem.acquire().await.unwrap();
        println!("Task {} running", i);
        tokio::time::sleep(Duration::from_secs(1)).await;
    });
}
```

## API Reference: IO Operations

### AsyncRead and AsyncWrite Traits

```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn example(reader: impl tokio::io::AsyncRead, mut writer: impl tokio::io::AsyncWrite) {
    let mut buf = [0; 1024];
    let n = reader.read(&mut buf).await?;

    writer.write_all(&buf[..n]).await?;
    writer.flush().await?;
}
```

### TCP Listener and Stream

```rust
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("Connection from {}", addr);

        tokio::spawn(async move {
            handle_connection(socket).await.ok();
        });
    }
}

async fn handle_connection(mut socket: tokio::net::TcpStream) -> Result<()> {
    let mut buf = [0; 1024];
    loop {
        let n = socket.read(&mut buf).await?;
        if n == 0 { break; }
        socket.write_all(&buf[..n]).await?;
    }
    Ok(())
}
```

### Splitting Bidirectional IO

```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};

let (mut reader, mut writer) = socket.into_split();

tokio::spawn(async move {
    let mut buf = [0; 1024];
    if let Ok(n) = reader.read(&mut buf).await {
        writer.write_all(&buf[..n]).await.ok();
    }
});
```

### Stdin/Stdout Operations

```rust
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[tokio::main]
async fn main() -> Result<()> {
    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();

    let mut reader = BufReader::new(stdin);
    let mut line = String::new();

    loop {
        line.clear();
        reader.read_line(&mut line).await?;
        stdout.write_all(line.as_bytes()).await?;
        stdout.flush().await?;
    }
}
```

### Buffered IO

```rust
use tokio::io::{BufReader, BufWriter, AsyncReadExt, AsyncWriteExt};

let reader = BufReader::new(socket);
let writer = BufWriter::new(socket);

// Read/write operations are buffered
```

## Common Patterns

### Timeout Pattern

```rust
match tokio::time::timeout(Duration::from_secs(5), operation()).await {
    Ok(Ok(result)) => println!("Success: {:?}", result),
    Ok(Err(e)) => println!("Operation error: {}", e),
    Err(_) => println!("Timeout!"),
}
```

### Retry Loop

```rust
for attempt in 1..=3 {
    match operation().await {
        Ok(result) => return Ok(result),
        Err(e) => {
            if attempt < 3 {
                tokio::time::sleep(Duration::from_secs(attempt as u64)).await;
            } else {
                return Err(e);
            }
        }
    }
}
```

### Broadcasting State Changes

```rust
let (tx, _) = tokio::sync::broadcast::channel(100);

// Notifier
tokio::spawn({
    let tx = tx.clone();
    async move {
        for i in 0..10 {
            tx.send(i).ok();
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
});

// Subscribers
for _ in 0..3 {
    let mut rx = tx.subscribe();
    tokio::spawn(async move {
        while let Ok(val) = rx.recv().await {
            println!("Got: {}", val);
        }
    });
}
```

### Resource Pooling with Semaphore

```rust
let pool = Arc::new(tokio::sync::Semaphore::new(10)); // 10 concurrent

for task_id in 0..100 {
    let pool = Arc::clone(&pool);
    tokio::spawn(async move {
        let _permit = pool.acquire().await.unwrap();
        expensive_operation(task_id).await;
    });
}
```

### Safe Shared State

**Correct Pattern:**

```rust
struct AppState {
    counter: tokio::sync::Mutex<i32>,
}

let state = Arc::new(AppState {
    counter: tokio::sync::Mutex::new(0),
});

tokio::spawn({
    let state = Arc::clone(&state);
    async move {
        let mut counter = state.counter.lock().await;
        *counter += 1;
    }
});
```

**Incorrect Pattern (will deadlock):**

```rust
let counter = Arc::new(std::sync::Mutex::new(0));

// This deadlocks:
let mut val = counter.lock().unwrap(); // locks synchronously
some_async_operation().await; // but async runtime can't switch tasks!
```

## Graceful Shutdown and Termination

### Signal Handling

```rust
use tokio::signal;

#[tokio::main]
async fn main() -> Result<()> {
    let shutdown = async {
        signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
    };

    tokio::select! {
        _ = shutdown => println!("Shutdown signal received"),
        _ = run_server() => {},
    }

    Ok(())
}

async fn run_server() {
    // server implementation
}
```

### Multiple Shutdown Signals

```rust
use tokio::signal::unix::{signal, SignalKind};

let mut sigterm = signal(SignalKind::terminate())?;
let mut sigint = signal(SignalKind::interrupt())?;

tokio::select! {
    _ = sigterm.recv() => println!("SIGTERM"),
    _ = sigint.recv() => println!("SIGINT"),
    _ = ctrl_c() => println!("Ctrl+C"),
}
```

Requires `signal` feature. `ctrl_c()` is cross-platform; `signal()` is Unix-only.

### Graceful Shutdown with Task Cleanup

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let (shutdown_tx, shutdown_rx) = tokio::sync::broadcast::channel(1);

    // Spawn server task
    let server_handle = tokio::spawn(run_server(shutdown_rx));

    // Wait for signal
    tokio::signal::ctrl_c().await?;
    println!("Shutdown signal, notifying tasks...");

    drop(shutdown_tx); // Signals all subscribers to shutdown

    server_handle.await??; // Wait for graceful completion

    println!("Shutdown complete");
    Ok(())
}

async fn run_server(mut shutdown: tokio::sync::broadcast::Receiver<()>) -> Result<()> {
    tokio::select! {
        result = server_loop() => result,
        _ = shutdown.recv() => {
            println!("Server shutting down gracefully");
            Ok(())
        }
    }
}
```

### CancellationToken Pattern (from tokio-util)

```rust
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> Result<()> {
    let token = CancellationToken::new();

    // Spawn worker
    let token_clone = token.clone();
    let worker = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = token_clone.cancelled() => {
                    println!("Worker cancelled, cleaning up...");
                    break;
                }
                _ = do_work() => {},
            }
        }
    });

    // Wait for signal then cancel
    tokio::signal::ctrl_c().await?;
    token.cancel();

    worker.await?;
    Ok(())
}
```

## Error Handling in Async Contexts

### Using Result with ?

```rust
async fn operation() -> Result<String> {
    let data = fetch_data().await?;
    let processed = transform_data(data)?;
    Ok(processed)
}

#[tokio::main]
async fn main() -> Result<()> {
    let result = operation().await?;
    println!("{}", result);
    Ok(())
}
```

### Handling Task Panics

```rust
match tokio::spawn(async {
    panic!("Task panicked!");
}).await {
    Ok(result) => println!("Success: {:?}", result),
    Err(e) if e.is_panic() => println!("Task panicked: {:?}", e),
    Err(e) if e.is_cancelled() => println!("Task was cancelled"),
    Err(e) => println!("Task error: {}", e),
}
```

### anyhow Pattern (Recommended for Applications)

```rust
use anyhow::{Result, Context};

async fn operation() -> Result<String> {
    let data = fetch_data()
        .await
        .context("Failed to fetch data")?;
    Ok(data)
}

#[tokio::main]
async fn main() -> Result<()> {
    operation().await?;
    Ok(())
}
```

### thiserror Pattern (For Libraries)

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    Parse(String),
}

async fn operation() -> Result<String, MyError> {
    let data = fetch_data().await?;
    Ok(data)
}
```

## Integration with Synchronous Code

### Blocking from Async Code

**For blocking IO/CPU:**

```rust
let result = tokio::task::spawn_blocking(|| {
    std::fs::read_to_string("file.txt")
}).await??;
```

**For blocking operations in multi-threaded runtime:**

```rust
tokio::task::block_in_place(|| {
    expensive_computation()
});
```

### Async from Synchronous Code (Runtime Guard Required)

```rust
fn sync_function_calling_async() {
    let runtime = tokio::runtime::Runtime::new().unwrap();

    let result = runtime.block_on(async {
        async_operation().await
    });
}
```

**Don't do this in sync code:**

```rust
// WRONG - will panic if not in async context
tokio::spawn(async { /* ... */ }); // Panics if no runtime!
```

### Message Passing Between Sync and Async

```rust
use std::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel();

    // Sync thread
    std::thread::spawn(move || {
        tx.send("Hello from sync").unwrap();
    });

    // Async code (use separate receiver if needed)
    tokio::spawn(async move {
        if let Ok(msg) = rx.recv_timeout(Duration::from_secs(1)) {
            println!("Got: {}", msg);
        }
    });
}
```

Better: Use `tokio::sync::mpsc` from async and `tokio::sync::mpsc::UnboundedReceiver` in sync code with a spawned task.

## Configuration & Runtime Builder Options

### Builder Pattern

```rust
use tokio::runtime::Builder;

fn main() -> std::io::Result<()> {
    let rt = Builder::new_multi_thread()
        .worker_threads(8)
        .thread_name("my-runtime")
        .thread_stack_size(2 * 1024 * 1024)
        .event_interval(61) // Check IO/timers every 61 task schedules
        .global_queue_interval(31) // Fairness check interval
        .enable_io()
        .enable_time()
        .build()?;

    rt.block_on(async { /* code */ })
}
```

### Key Options

| Option | Default | Notes |
|--------|---------|-------|
| `worker_threads(n)` | Num CPUs | Number of worker threads for multi-threaded |
| `thread_name(name)` | "tokio-runtime-worker" | Thread name prefix |
| `thread_stack_size(size)` | Platform default | Stack size per thread |
| `event_interval(n)` | 61 | Poll IO after n task schedules |
| `global_queue_interval(n)` | 31 | Check global queue every n iterations |
| `enable_all()` | N/A | Shorthand for enable_io() + enable_time() |

### Current-Thread Runtime

For single-threaded environments:

```rust
let rt = Builder::new_current_thread()
    .enable_all()
    .build()?;
```

## Common Pitfalls and Solutions

| Pitfall | Problem | Solution |
|---------|---------|----------|
| Using `std::sync::Mutex` across `.await` | Deadlock: task holds lock, can't reschedule | Use `tokio::sync::Mutex` always in async |
| Blocking operations without spawn_blocking | Stalls all tasks on that worker thread | Use `spawn_blocking()` or `block_in_place()` |
| Unbounded channels | Memory bloat from queue growth | Use `channel(capacity)` with bounded size |
| Panicking in tasks | Task dies silently if handle not awaited | Always await handles or use `.catch_unwind()` |
| Holding references across await | May outlive the future they belong to | Ensure references are 'static or fully owned |
| Forgetting waker signals | Task hangs forever waiting for IO | Use high-level primitives (channels, notify) |
| Spawning without Send bound | Code won't compile | Mark types with `#[tokio::main(flavor = "multi_thread")]` or use `spawn_local()` |
| Not awaiting final tasks | Tasks cancelled on shutdown | Collect handles and await before exit |
| Tight loop without yield | Other tasks starve | Insert `tokio::task::yield_now().await` |

## CLI Tools and Diagnostics

### Tokio Console (Diagnostics)

Install: `cargo install tokio-console`

Run your app with:

```bash
TOKIO_CONSOLE=1 cargo run
```

Then connect with `tokio-console` to see live task graph, metrics, and resource usage.

### Testing with Tokio

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_async_operation() {
        let result = my_async_function().await;
        assert_eq!(result, 42);
    }
}
```

Requires `macros` feature.

## Troubleshooting

### "no default runtime found" Error

**Cause**: Trying to call `tokio::spawn()` without a runtime.

**Solution**:
```rust
#[tokio::main]
async fn main() { /* ... */ }
```

Or manually create a runtime before spawning.

### Deadlock with Synchronous Code

**Cause**: Using `std::sync::Mutex` or `.lock().unwrap()` across `.await`.

**Solution**: Replace with `tokio::sync::Mutex` and use `.lock().await`.

### Tasks Not Running

**Cause**:
- Runtime dropped before tasks complete
- Current-thread runtime with no execution trigger
- Tasks not awaited

**Solution**:
- Keep runtime alive until tasks complete
- For current-thread, call `.block_on()` explicitly
- Collect JoinHandles and await them before shutdown

### Timeout Always Triggers

**Cause**: Operation genuinely takes longer than timeout, or wrong timeout duration.

**Solution**:
- Increase timeout
- Profile with tokio-console
- Check if blocking calls are properly offloaded to `spawn_blocking`

### Memory Leak with Channels

**Cause**: Sender clones never dropped, or receiver tasks never exit.

**Solution**:
- Explicitly drop sender when done: `drop(tx);`
- Break receive loops when channel closes
- Use bounded channels to detect bloat

### High CPU Usage

**Cause**: Tight busy-wait loop, missing `.await`, or spawn_blocking saturation.

**Solution**:
- Ensure all async work uses `.await` at reasonable intervals
- Don't use busy loops; use `notify()` or channels
- Monitor with tokio-console to identify hot tasks

### Task Panic Not Caught

**Cause**: JoinHandle awaited with panic but no panic handler.

**Solution**: Set runtime panic hook:
```rust
std::panic::set_hook(Box::new(|panic_info| {
    eprintln!("Panic: {}", panic_info);
}));
```

## Integration Notes: Feature Combinations for MCP Servers

### Minimal MCP (Stdio Only)

```toml
tokio = { version = "1.48", features = ["rt-multi-thread", "macros", "io-std"] }
```

### Standard MCP (Stdio + TCP)

```toml
tokio = { version = "1.48", features = ["rt-multi-thread", "macros", "io-std", "net", "sync"] }
```

### Production MCP (Full Features)

```toml
tokio = { version = "1.48", features = ["rt-multi-thread", "macros", "io-std", "net", "sync", "signal", "time", "io-util"] }
```

### Testing MCP

```toml
[dev-dependencies]
tokio = { version = "1.48", features = ["full"] }
```

## Where to Find More Information

- **Official Tokio Book**: https://tokio.rs/tokio/tutorial
- **API Documentation**: https://docs.rs/tokio/latest/tokio/
- **GitHub Examples**: https://github.com/tokio-rs/tokio/tree/master/examples
- **Tokio Discord**: https://discord.gg/tokio
- **Mini-Redis Example**: https://github.com/tokio-rs/mini-redis (graceful shutdown patterns)
- **Tokio Console**: https://tokio.rs/tokio/topics/tracing-next-steps (diagnostics)
- **Async Rust Book**: https://rust-lang.github.io/async-book/
