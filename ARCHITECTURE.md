# Architecture

This document describes the system architecture and design decisions for the Rust MCP Server Starter Template.

## Table of Contents

- [Overview](#overview)
- [Design Principles](#design-principles)
- [Architecture Layers](#architecture-layers)
- [Module Structure](#module-structure)
- [Data Flow](#data-flow)
- [Configuration Management](#configuration-management)
- [Logging Strategy](#logging-strategy)
- [Transport Abstraction](#transport-abstraction)
- [Error Handling](#error-handling)
- [Concurrency Model](#concurrency-model)
- [Security Considerations](#security-considerations)
- [Performance Considerations](#performance-considerations)
- [Extension Points](#extension-points)

## Overview

The MCP Server Starter Template follows a **layered architecture** with clear separation of concerns:

```
┌─────────────────────────────────────────┐
│         Binary Layer (main.rs)          │
│  CLI Parsing, Init, Orchestration       │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│    Transport Layer (transport/)         │
│  Stdio, HTTP Transport Implementations  │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│   Service Layer (service/)              │
│  MCP Protocol Logic, Tools, Resources   │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│   Foundation Layer                      │
│  Config, Logging, Error Handling        │
└─────────────────────────────────────────┘
```

## Design Principles

### 1. Separation of Concerns
Each module has a single, well-defined responsibility:
- **config**: Configuration loading and merging
- **logging**: Structured logging setup
- **transport**: Transport protocol implementations
- **service**: MCP business logic
- **cli**: Command-line interface
- **error**: Error type definitions

### 2. Dependency Inversion
Higher layers depend on abstractions, not concrete implementations:
- Transport layer uses traits, not specific transport types
- Service layer is transport-agnostic
- Configuration is injected, not hardcoded

### 3. Library-First Design
Core functionality lives in `lib.rs`, making it:
- Testable without running the binary
- Reusable in other projects
- Easier to maintain and refactor

### 4. Explicit Over Implicit
- Configuration sources are clearly documented
- Transport selection is explicit (CLI arg or config)
- Dependencies are managed at the crate level
- Error types are concrete and typed (no `Box<dyn Error>`)

### 5. Production-Ready Defaults
- Non-blocking file logging with rotation
- Structured logging with context
- Graceful shutdown handling
- Proper error propagation

## Architecture Layers

### Layer 1: Foundation

**Modules**: `config`, `logging`, `error`

**Purpose**: Provides core infrastructure used by all other layers

**Key Components**:
- `Config`: Hierarchical configuration structure
- `TemplateError`: Typed error enumeration
- `init_logging()`: Logging initialization with WorkerGuard

**Design Decisions**:
- **figment** for configuration: Supports TOML, env vars, and merging
- **tracing** ecosystem: Async-first, structured logging
- **thiserror 2.0**: Type-safe error handling with source chaining

### Layer 2: Service

**Modules**: `service`, `service/tools`, `service/resources`, `service/prompts`

**Purpose**: Implements MCP protocol logic and business rules

**Key Components**:
- `TemplateService`: Main service struct with `#[tool_router]`
- Tool implementations: Echo, Calculator, Counter
- Resource implementations: Server info
- Prompt implementations: Code review

**Design Decisions**:
- **rmcp macros**: `#[tool]`, `#[tool_router]` for automatic tool discovery
- **Shared state**: `Arc<Mutex<State>>` for thread-safe state management
- **Async throughout**: All tool handlers are async

### Layer 3: Transport

**Modules**: `transport`, `transport/stdio`, `transport/http`

**Purpose**: Abstracts transport protocol differences

**Key Components**:
- `Transport` enum: Stdio | Http
- `stdio::serve()`: Standard I/O transport
- `http::serve()`: HTTP + SSE transport

**Design Decisions**:
- **Transport abstraction**: Enum-based dispatch for simplicity
- **Graceful shutdown**: Signal handling for both transports
- **Tokio-native**: Uses tokio::io and tokio::net

### Layer 4: Binary

**Module**: `main.rs`, `cli`

**Purpose**: Application entry point and orchestration

**Key Components**:
- `Cli` struct: Command-line interface definition
- `main()`: Initialization and transport selection

**Design Decisions**:
- **clap derive API**: Clean, type-safe CLI definition
- **Early initialization**: Config and logging set up before server start
- **Result return**: Proper error handling and exit codes

## Module Structure

```
src/
├── lib.rs                    # Public API, prelude
├── main.rs                   # Binary entry point
├── cli.rs                    # CLI definition (clap)
├── error.rs                  # Error types (thiserror)
├── config/
│   └── mod.rs                # Config structs and loading
├── logging/
│   └── mod.rs                # Logging initialization
├── transport/
│   ├── mod.rs                # Transport enum and factory
│   ├── stdio.rs              # Stdio transport
│   └── http.rs               # HTTP transport
└── service/
    ├── mod.rs                # Service struct and handler
    ├── tools.rs              # Tool implementations
    ├── resources.rs          # Resource implementations
    └── prompts.rs            # Prompt implementations
```

### Module Dependencies

```
main.rs
  ├── cli.rs
  ├── config/mod.rs
  ├── logging/mod.rs
  ├── transport/mod.rs
  │   ├── stdio.rs
  │   └── http.rs
  └── service/mod.rs
      ├── tools.rs
      ├── resources.rs
      └── prompts.rs

error.rs (used by all modules)
```

## Data Flow

### Startup Sequence

1. **Parse CLI arguments** (clap)
2. **Load configuration** (figment: TOML → Env → CLI)
3. **Initialize logging** (tracing + appender)
4. **Create service** (TemplateService with tools/resources/prompts)
5. **Select transport** (based on CLI arg or config)
6. **Start server** (serve on selected transport)
7. **Handle requests** (MCP protocol messages)
8. **Graceful shutdown** (on SIGINT/SIGTERM)

### Request Processing Flow

```
Transport Layer        Service Layer           MCP Protocol
     │                      │                       │
     ├─ Receive Request ───►│                       │
     │                      ├─ Parse MCP Message ──►│
     │                      │                       │
     │                      │◄── Tool Call ─────────┤
     │                      ├─ Execute Tool         │
     │                      ├─ Generate Response    │
     │                      │                       │
     │◄── Send Response ────┤                       │
     │                      │                       │
```

### Configuration Merge Order

```
1. config/default.toml    (lowest priority)
         ↓
2. Environment Variables  (MCP_* prefix)
         ↓
3. CLI Arguments          (highest priority)
         ↓
    Final Config
```

## Configuration Management

### Design

**Pattern**: Hierarchical configuration with layered merging

**Library**: figment 0.10.x

**Structure**:
```rust
Config {
    server: ServerConfig {
        name: String,
        version: String,
    },
    logging: LoggingConfig {
        level: String,
        file: PathBuf,
        targets: String,
    },
    transport: TransportConfig {
        default: Transport,
        http_port: u16,
        http_host: String,
    },
}
```

### Loading Process

1. Load `config/default.toml` using `Toml` provider
2. Merge environment variables with `Env` provider (prefix: `MCP_`)
3. Merge CLI arguments (if provided)
4. Extract into `Config` struct with validation

### Extension

To add new config fields:
1. Add field to relevant struct in `src/config/mod.rs`
2. Add default value to `config/default.toml`
3. Document env var in `.env.example`
4. Update README configuration section

## Logging Strategy

### Design

**Pattern**: Structured logging with multiple outputs and file rotation

**Libraries**: tracing + tracing-subscriber + tracing-appender

**Features**:
- Configurable log levels (trace, debug, info, warn, error)
- Multiple targets (console, file, or both)
- Non-blocking file writes (prevents blocking async tasks)
- Daily log rotation
- Structured fields for context

### Implementation

```rust
// Logging initialization
let file_appender = RollingFileAppender::new(Rotation::DAILY, "logs", "mcp-server.log");
let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

let subscriber = Registry::default()
    .with(EnvFilter::new(&config.logging.level))
    .with(fmt::layer().with_writer(std::io::stdout))  // Console
    .with(fmt::layer().with_writer(non_blocking));     // File

tracing::subscriber::set_global_default(subscriber)?;
```

### Best Practices

- Use `info!` for important events (startup, shutdown, config changes)
- Use `debug!` for detailed operational logs
- Use `warn!` for recoverable errors
- Use `error!` for critical failures
- Include context with structured fields: `info!(tool = "echo", "Tool executed")`

## Transport Abstraction

### Design

**Pattern**: Enum-based transport selection with factory function

**Transports**:
- **stdio**: Standard input/output (for child process invocation)
- **http**: HTTP with Server-Sent Events (for network communication)

### Transport Enum

```rust
pub enum Transport {
    Stdio,
    Http,
}
```

### Factory Pattern

```rust
pub async fn create_transport(
    transport: Transport,
    config: &Config,
    service: TemplateService,
) -> Result<()> {
    match transport {
        Transport::Stdio => stdio::serve(service).await,
        Transport::Http => http::serve(service, config).await,
    }
}
```

### Stdio Transport

**Use Case**: Running as child process, CLI invocation

**Implementation**:
- Reads from `tokio::io::stdin()`
- Writes to `tokio::io::stdout()`
- Line-buffered for protocol messages

**Shutdown**: Exits when stdin is closed

### HTTP Transport

**Use Case**: Network-accessible server, remote clients

**Implementation**:
- Binds to configured host:port
- Accepts TCP connections
- Uses HTTP + SSE for bidirectional communication
- Spawns task per connection

**Shutdown**: Listens for SIGINT/SIGTERM, stops accepting new connections

## Error Handling

### Design

**Pattern**: Typed errors with source chaining

**Library**: thiserror 2.0

**Error Types**:
```rust
#[derive(Error, Debug)]
pub enum TemplateError {
    #[error("Configuration error: {0}")]
    Config(#[from] figment::Error),

    #[error("Logging initialization failed: {0}")]
    Logging(String),

    #[error("Transport error: {0}")]
    Transport(#[from] std::io::Error),

    #[error("Service error: {0}")]
    Service(String),
}

pub type Result<T> = std::result::Result<T, TemplateError>;
```

### Error Propagation

- Use `?` operator throughout
- Convert underlying errors with `#[from]`
- Add context at boundaries
- Log errors before returning to user

### MCP Error Responses

Tools return `CallToolResult`:
```rust
// Success
CallToolResult::success(vec![Content::text("result")])

// Error
CallToolResult::error("error message")
```

## Concurrency Model

### Runtime

**tokio 1.48.x** with multi-threaded runtime

```rust
#[tokio::main]
async fn main() -> Result<()> {
    // Async entry point
}
```

### Async Boundaries

- All tool handlers are `async fn`
- Transport implementations are fully async
- Blocking operations use `tokio::task::spawn_blocking`

### Shared State

**Pattern**: `Arc<Mutex<State>>` for thread-safe shared state

```rust
pub struct TemplateService {
    state: Arc<tokio::sync::Mutex<State>>,
}
```

**Why `tokio::sync::Mutex`?**
- Async-aware (doesn't block async runtime)
- Required for `.await` inside locked sections

### Concurrency Safety

- State mutations are serialized through Mutex
- HTTP transport spawns independent tasks per connection
- No shared mutable state outside Mutex

## Security Considerations

### Configuration

- Secrets should come from environment variables, not TOML files
- TOML files with secrets (*.local.toml) are gitignored
- .env files are gitignored

### Input Validation

- All tool parameters should be validated
- Use serde for deserialization (type-safe)
- Validate ranges and formats before processing

### Network Security

- HTTP server binds to 0.0.0.0 by default (configure for production)
- No authentication/authorization (template, not production-ready)
- Users should add TLS and auth as needed

### Logging

- Use structured logging (prevents log injection)
- Avoid logging sensitive data
- Sanitize user input before logging

## Performance Considerations

### Non-Blocking I/O

- **File logging**: Uses `tracing_appender::non_blocking`
- **Network I/O**: Fully async with tokio
- **Stdout/stdin**: Async with tokio::io

### Memory Management

- Log rotation prevents unbounded disk usage
- HTTP connections have configurable limits
- Buffer sizes are tunable

### Optimization Opportunities

- Tool handlers can be optimized independently
- Shared state should minimize lock contention
- Consider caching for expensive operations

## Extension Points

### Adding a New Tool

1. Define function in `src/service/tools.rs`:
```rust
#[tool(description = "My tool")]
pub async fn my_tool(param: String) -> CallToolResult {
    // Implementation
}
```

2. Tool is auto-discovered via `#[tool_router]` on `TemplateService`

### Adding a New Resource

1. Implement `ResourceProvider` trait in `src/service/resources.rs`
2. Register with service in `TemplateService::new()`

### Adding a New Prompt

1. Implement `PromptProvider` trait in `src/service/prompts.rs`
2. Register with service in `TemplateService::new()`

### Adding a New Transport

1. Create `src/transport/newtransport.rs`
2. Add variant to `Transport` enum
3. Implement `serve()` function
4. Add to factory in `create_transport()`
5. Update CLI enum for clap

### Adding Configuration Fields

1. Add field to struct in `src/config/mod.rs`
2. Add default to `config/default.toml`
3. Document in `.env.example` and README
4. Use in relevant module

## Architecture Decisions Records (ADRs)

### ADR-001: Library + Binary Structure

**Decision**: Use library crate + binary crate pattern

**Rationale**:
- Testability: Can test library code without running binary
- Reusability: Core logic can be used in other projects
- Separation: Clear boundary between CLI and business logic

**Alternatives Considered**: Single binary crate (rejected: harder to test)

### ADR-002: figment for Configuration

**Decision**: Use figment instead of config-rs or manual parsing

**Rationale**:
- Native TOML and environment variable support
- Excellent merge semantics
- Type-safe extraction with serde

**Alternatives Considered**: config-rs (similar), manual parsing (too much work)

### ADR-003: tracing for Logging

**Decision**: Use tracing ecosystem instead of log + env_logger

**Rationale**:
- Structured logging with fields
- Async-first design
- Better context propagation
- Standard in Rust async ecosystem

**Alternatives Considered**: log + env_logger (less structured), slog (more complex)

### ADR-004: thiserror for Errors

**Decision**: Use thiserror for library errors (not anyhow)

**Rationale**:
- Libraries should expose concrete error types
- Type safety for error handling
- Rust 2024 compatible (version 2.0)

**Alternatives Considered**: anyhow (only for applications), manual impl (too verbose)

### ADR-005: Enum-Based Transport Selection

**Decision**: Use `Transport` enum with match-based dispatch

**Rationale**:
- Simple and explicit
- Easy to understand for template users
- No dynamic dispatch overhead

**Alternatives Considered**: Trait objects (more complex), separate binaries (harder to maintain)

### ADR-006: rmcp for MCP Protocol

**Decision**: Use rmcp library (not official SDK)

**Rationale**:
- Mature and well-documented
- Excellent macro support for ergonomics
- Active maintenance
- User explicitly requested it

**Alternatives Considered**: Official Rust SDK (less ergonomic at time of decision)

## Diagrams

### Component Diagram

```
┌───────────────────────────────────────────────────┐
│                    Binary                         │
│  ┌─────────┐  ┌─────────┐  ┌──────────┐          │
│  │   CLI   │  │  Main   │  │  Config  │          │
│  └────┬────┘  └────┬────┘  └─────┬────┘          │
└───────┼───────────┼─────────────┼────────────────┘
        │           │             │
        │           ▼             ▼
        │      ┌─────────┐   ┌─────────┐
        │      │ Logging │   │  Error  │
        │      └─────────┘   └─────────┘
        │
        ▼
┌───────────────────────────────────────────────────┐
│                  Transport                        │
│  ┌─────────┐  ┌─────────┐                        │
│  │  Stdio  │  │  HTTP   │                        │
│  └────┬────┘  └────┬────┘                        │
└───────┼────────────┼───────────────────────────────┘
        │            │
        └────────┬───┘
                 ▼
┌────────────────────────────────────────────────────┐
│                   Service                          │
│  ┌─────────┐  ┌──────────┐  ┌─────────┐          │
│  │  Tools  │  │Resources │  │ Prompts │          │
│  └─────────┘  └──────────┘  └─────────┘          │
└────────────────────────────────────────────────────┘
```

### State Diagram

```
     ┌─────────┐
     │  Start  │
     └────┬────┘
          │
          ▼
    ┌──────────────┐
    │ Parse CLI    │
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │ Load Config  │
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │ Init Logging │
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │Create Service│
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │Start Transport│
    └──────┬───────┘
           │
           ▼
    ┌──────────────┐
    │   Running    │◄──┐
    └──────┬───────┘   │
           │           │
       ┌───▼───────┐   │
       │Handle Req │───┘
       └───────────┘
           │
           ▼ (SIGINT/SIGTERM)
    ┌──────────────┐
    │   Shutdown   │
    └──────┬───────┘
           │
           ▼
     ┌─────────┐
     │  Exit   │
     └─────────┘
```

## Future Architecture Considerations

### Potential Improvements

1. **Plugin System**: Dynamic tool loading via shared libraries
2. **Metrics**: Prometheus metrics for observability
3. **Rate Limiting**: Per-client rate limiting for HTTP transport
4. **Connection Pooling**: For resources that need external connections
5. **Caching Layer**: For expensive resource operations
6. **Auth/AuthZ**: Authentication and authorization middleware
7. **TLS Support**: HTTPS transport for production
8. **Health Checks**: Liveness and readiness endpoints

### Scalability Considerations

- Current design is single-process
- For horizontal scaling, consider:
  - Stateless design (no shared state)
  - External state store (Redis, database)
  - Load balancer for HTTP transport

---

**Last Updated**: November 24, 2025
**Version**: 0.1.0 (Planning Phase)
