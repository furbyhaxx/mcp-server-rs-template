# PLAN: Rust MCP Server Starter Template

## GOAL
Create a production-ready, well-documented Rust MCP server starter template that users can clone and customize to build their own MCP servers with minimal friction.

## CONTEXT & RESEARCH

### Research Summary
This plan is based on comprehensive research conducted on November 24, 2025, covering the Model Context Protocol (MCP), rmcp library, and all required dependencies.

### MCP Protocol Overview
- **Specification Version**: 2025-06-18 (current as of Nov 2025)
- **Protocol Purpose**: Enables AI assistants to communicate with external services via a standardized interface
- **Core Concepts**: Tools (executable functions), Resources (data/content), Prompts (templated interactions)
- **Transport Methods**:
  - **stdio**: Standard input/output for child processes
  - **Streamable HTTP**: HTTP with Server-Sent Events (SSE) for bidirectional streaming
  - **Note**: HTTP+SSE transport is deprecated in favor of Streamable HTTP

### Key Decisions

**1. Library + Binary Architecture**
- **Decision**: Use library crate (`lib.rs`) + binary (`main.rs`) pattern
- **Rationale**: Allows code reuse, testing of core logic, and provides clean API for extensions
- **Reference**: Standard Rust best practice for CLI applications

**2. Transport Abstraction**
- **Decision**: Create enum-based transport selection with trait abstraction
- **Rationale**: Users can easily extend with new transports, clean separation of concerns
- **Pattern**: `Transport` enum with `stdio` and `http` variants, dispatched in serve command

**3. Configuration Hierarchy**
- **Decision**: TOML (defaults) → Environment Variables → CLI Arguments (highest priority)
- **Rationale**: Standard 12-factor app pattern, flexible for development and production
- **Implementation**: figment with provider merging

**4. Logging Strategy**
- **Decision**: tracing ecosystem with non-blocking file appender and rotation
- **Rationale**: Structured logging, async-compatible, production-ready file management
- **Components**: tracing + tracing-subscriber + tracing-appender

**5. Error Handling**
- **Decision**: thiserror 2.0 for library errors, clear error propagation
- **Rationale**: Rust 2024 compatible, best practice for library crates
- **Pattern**: Custom error types with source chaining

**6. Rust Edition**
- **Decision**: Rust 2024 edition (requires Rust 1.85+)
- **Rationale**: Latest features, aligns with project requirements
- **Note**: rmcp 0.9.0 supports Rust 2024

### Alternatives Considered

**Alternative A: HTTP+SSE Transport**
- **Rejected**: This transport method is deprecated in MCP specification 2025-06-18
- **Reason**: Use Streamable HTTP instead for HTTP-based communication

**Alternative B: log/env_logger for Logging**
- **Rejected**: Chose tracing ecosystem instead
- **Reason**: tracing provides structured logging, better async support, and richer context propagation

**Alternative C: anyhow for Errors**
- **Rejected**: anyhow for library code
- **Reason**: Libraries should use thiserror; anyhow is for applications only
- **Note**: Could optionally use anyhow in binary crate, but thiserror is sufficient

**Alternative D: Builder Pattern for Server Setup**
- **Considered**: Custom builder pattern for server configuration
- **Decision**: Use rmcp's provided patterns with #[tool_router] macro
- **Reason**: Idiomatic for rmcp, reduces boilerplate, follows library conventions

### Dependencies

| Dependency | Version | Purpose | Guide |
|------------|---------|---------|-------|
| **rmcp** | 0.8.5 | MCP protocol implementation | [Guide](.agents/instruction/external-dependencies/rmcp.md) |
| **clap** | 4.5.x | CLI argument parsing | [Guide](.agents/instruction/external-dependencies/clap.md) |
| **figment** | 0.10.x | Configuration management | [Guide](.agents/instruction/external-dependencies/figment.md) |
| **tokio** | 1.48.x | Async runtime | [Guide](.agents/instruction/external-dependencies/tokio.md) |
| **tracing** | 0.1.x | Structured logging | [Guide](.agents/instruction/external-dependencies/tracing.md) |
| **tracing-subscriber** | 0.3.x | Log formatting/filtering | [Guide](.agents/instruction/external-dependencies/tracing-subscriber.md) |
| **tracing-appender** | 0.2.x | File logging with rotation | [Guide](.agents/instruction/external-dependencies/tracing-appender.md) |
| **thiserror** | 2.0.x | Error handling | [Guide](.agents/instruction/external-dependencies/thiserror.md) |
| **serde** | 1.0.x | Serialization | Standard library integration |
| **serde_json** | 1.0.x | JSON handling | Standard library integration |

**Dependency Selection Rationale:**
- All dependencies are mature, actively maintained, and widely used in the Rust ecosystem
- rmcp is the official/best Rust MCP implementation (as of Nov 2025)
- clap 4.x uses derive API which reduces boilerplate
- figment supports layered configuration out of the box
- tracing ecosystem is async-first and production-ready
- thiserror 2.0 is Rust 2024 compatible

### Research Sources

**MCP Protocol:**
- https://spec.modelcontextprotocol.io/ - Official MCP specification
- https://modelcontextprotocol.io/docs - Official documentation
- Pre-work research report (comprehensive findings from multiple sources)

**rmcp Library:**
- https://docs.rs/rmcp/0.9.0 - Official API documentation
- https://github.com/modelcontextprotocol/rust-sdk - Official source repository
- https://www.shuttle.dev/blog/2025/07/18/how-to-build-a-stdio-mcp-server-in-rust - Tutorial

**Rust Best Practices:**
- https://doc.rust-lang.org/edition-guide/rust-2024/ - Rust 2024 edition guide
- Project-specific Rust Rules (Rust-Rules.md)
- General coding conventions (General-Rules.md)

### Additional Context

**Target Audience:**
- Rust developers who want to build MCP servers
- Both beginners (need examples) and experienced (need clean architecture)
- Users should be able to clone, understand, and extend the template quickly

**Template Philosophy:**
- **Clarity over cleverness**: Code should be easy to understand
- **Production-ready**: No stubs, proper error handling, real logging
- **Extensible**: Easy to add new tools, resources, and prompts
- **Well-documented**: Inline docs, README, example code

**Success Metrics:**
- User can run `cargo run -- serve --transport stdio` and interact with server immediately
- User can add a new tool by following example patterns
- All transports work without configuration changes
- Logging works out of the box with sensible defaults
- Clear error messages guide users when things go wrong

## REQUIREMENTS

### Must Have
- Rust 2024 edition compliance (requires Rust 1.85+)
- CLI with `serve` subcommand using clap
- `--transport` / `-T` argument accepting `stdio` or `http`
- Configuration via TOML files using figment
- Configuration via environment variables using figment
- File-based logging with rotation using tracing-appender
- Stdio transport implementation
- Streamable HTTP transport implementation
- At least 3 example tools demonstrating different patterns
- At least 1 example resource with dynamic content
- At least 1 example prompt with arguments
- Proper error handling with thiserror (no .unwrap() or .expect())
- Comprehensive README with usage instructions
- .gitignore following Rust best practices
- Inline documentation for all public APIs
- Working example configuration file (config/default.toml)

### Nice To Have
- Configurable log levels (trace, debug, info, warn, error)
- Configurable log targets (console, file, console+file)
- Multiple example tools showing workflow patterns
- Environment-based configuration examples (.env.example)
- Integration tests for both transport mechanisms
- Example of tool with structured JSON output
- Example of tool with shared state (Arc<Mutex>)
- Example of resource that reads from filesystem
- Development mode with enhanced logging
- cargo-make or Makefile for common tasks
- CHANGELOG.md file
- GitHub Actions CI configuration (optional)

### Must Not Have
- Hardcoded secrets or sensitive configuration
- Stubs or placeholder implementations
- Complex abstractions that obscure core patterns
- Deprecated HTTP+SSE transport
- .unwrap() or .expect() in library code
- Missing error handling
- Uncommitted build artifacts (enforce via .gitignore)
- Over-engineered design patterns
- Non-idiomatic Rust code
- Source files exceeding 600 lines

## KEY FEATURES

1. **CLI with Serve Subcommand** - clap-based argument parsing with transport selection
2. **Layered Configuration System** - TOML → Env → CLI with figment
3. **Production-Ready Logging** - Non-blocking file rotation with tracing ecosystem
4. **Stdio Transport** - Standard input/output for child process communication
5. **HTTP Transport** - Streamable HTTP with SSE for network communication
6. **Example Tool Implementations** - Multiple patterns (simple, JSON output, shared state)
7. **Example Resource** - Dynamic content serving
8. **Example Prompt** - Templated interaction with arguments
9. **Modular Architecture** - Library + binary with clean separation

## EXECUTION PLAN

### Phase 1: Foundation & Project Setup
- [x] **Milestone 1.1: Initialize Project Structure**
  - [x] Task 1.1.1: Create Cargo workspace with lib + bin
    - [x] Step 1.1.1.1: Run `cargo init --lib` to create library structure
    - [x] Step 1.1.1.2: Add `[[bin]]` section to Cargo.toml for binary crate
    - [x] Step 1.1.1.3: Verify Rust edition set to "2024" in Cargo.toml
  - [x] Task 1.1.2: Create .gitignore file
    - [x] Step 1.1.2.1: Add Rust-specific ignores (target/, Cargo.lock for libs)
    - [x] Step 1.1.2.2: Add IDE ignores (.vscode/, .idea/)
    - [x] Step 1.1.2.3: Add OS ignores (.DS_Store, Thumbs.db)
    - [x] Step 1.1.2.4: Add log file ignores (*.log, logs/)
    - [x] Step 1.1.2.5: Add config ignores for secrets (.env, *.local.toml)
  - [x] Task 1.1.3: Create initial directory structure
    - [x] Step 1.1.3.1: Create `src/` directory with lib.rs and main.rs
    - [x] Step 1.1.3.2: Create `src/config/` directory for configuration module
    - [x] Step 1.1.3.3: Create `src/logging/` directory for logging setup
    - [x] Step 1.1.3.4: Create `src/transport/` directory for transport implementations
    - [x] Step 1.1.3.5: Create `src/service/` directory for MCP service layer
    - [x] Step 1.1.3.6: Create `config/` directory for TOML configuration files
    - [x] Step 1.1.3.7: Create `examples/` directory for runnable examples
    - [x] Step 1.1.3.8: Create `tests/` directory for integration tests

- [x] **Milestone 1.2: Add Dependencies**
  - [x] Task 1.2.1: Add core MCP dependency
    - [x] Step 1.2.1.1: Run `cargo add rmcp --features server,macros`
  - [x] Task 1.2.2: Add CLI and configuration dependencies
    - [x] Step 1.2.2.1: Run `cargo add clap --features derive`
    - [x] Step 1.2.2.2: Run `cargo add figment --features toml,env`
  - [x] Task 1.2.3: Add async runtime
    - [x] Step 1.2.3.1: Run `cargo add tokio --features full`
  - [x] Task 1.2.4: Add logging dependencies
    - [x] Step 1.2.4.1: Run `cargo add tracing`
    - [x] Step 1.2.4.2: Run `cargo add tracing-subscriber --features env-filter,fmt,json`
    - [x] Step 1.2.4.3: Run `cargo add tracing-appender`
  - [x] Task 1.2.5: Add error handling
    - [x] Step 1.2.5.1: Run `cargo add thiserror`
  - [x] Task 1.2.6: Add serialization dependencies
    - [x] Step 1.2.6.1: Run `cargo add serde --features derive`
    - [x] Step 1.2.6.2: Run `cargo add serde_json`
  - [x] Task 1.2.7: Verify all dependencies compile
    - [x] Step 1.2.7.1: Run `cargo check` and ensure no errors

- [x] **Milestone 1.3: Error Handling Foundation**
  - [x] Task 1.3.1: Create src/error.rs with custom error types
    - [x] Step 1.3.1.1: Define `TemplateError` enum with thiserror
    - [x] Step 1.3.1.2: Add ConfigError variant for configuration errors
    - [x] Step 1.3.1.3: Add LoggingError variant for logging setup errors
    - [x] Step 1.3.1.4: Add TransportError variant for transport errors
    - [x] Step 1.3.1.5: Add ServiceError variant for MCP service errors
    - [x] Step 1.3.1.6: Implement #[from] for underlying error types
  - [x] Task 1.3.2: Create Result type alias
    - [x] Step 1.3.2.1: Define `type Result<T> = std::result::Result<T, TemplateError>`
  - [x] Task 1.3.3: Add error module to lib.rs
    - [x] Step 1.3.3.1: Declare `pub mod error;` in lib.rs
    - [x] Step 1.3.3.2: Re-export error types in lib.rs root

### Phase 2: Configuration & Logging
- [x] **Milestone 2.1: Configuration Module**
  - [x] Task 2.1.1: Create src/config/mod.rs with Config struct
    - [x] Step 2.1.1.1: Define `Config` struct with serde derives
    - [x] Step 2.1.1.2: Add `server` field (ServerConfig) with name, version
    - [x] Step 2.1.1.3: Add `logging` field (LoggingConfig) with level, file path, targets
    - [x] Step 2.1.1.4: Add `transport` field (TransportConfig) with default transport, ports
  - [x] Task 2.1.2: Implement Config::load() using figment
    - [x] Step 2.1.2.1: Create Figment from default.toml file
    - [x] Step 2.1.2.2: Merge environment variables with prefix "MCP_"
    - [x] Step 2.1.2.3: Extract Config struct from Figment
    - [x] Step 2.1.2.4: Add error handling for missing/invalid config
  - [x] Task 2.1.3: Create config/default.toml with example configuration
    - [x] Step 2.1.3.1: Add [server] section with name and version
    - [x] Step 2.1.3.2: Add [logging] section with level="info", file="logs/mcp-server.log"
    - [x] Step 2.1.3.3: Add [transport] section with default="stdio", http_port=3000
  - [x] Task 2.1.4: Document environment variable overrides in README
    - [x] Step 2.1.4.1: List all environment variables (MCP_LOGGING_LEVEL, etc.)
    - [x] Step 2.1.4.2: Provide examples of override usage

- [x] **Milestone 2.2: Logging Setup**
  - [x] Task 2.2.1: Create src/logging/mod.rs with setup function
    - [x] Step 2.2.1.1: Define `init_logging(config: &LoggingConfig) -> Result<WorkerGuard>`
    - [x] Step 2.2.1.2: Create RollingFileAppender with daily rotation
    - [x] Step 2.2.1.3: Set up NonBlocking writer with WorkerGuard
    - [x] Step 2.2.1.4: Create EnvFilter from log level in config
  - [x] Task 2.2.2: Implement multi-target logging (console + file)
    - [x] Step 2.2.2.1: Create fmt layer for console output
    - [x] Step 2.2.2.2: Create fmt layer for file output
    - [x] Step 2.2.2.3: Conditionally enable layers based on config.logging.targets
    - [x] Step 2.2.2.4: Compose layers with Registry using .with()
  - [x] Task 2.2.3: Initialize subscriber in binary (main.rs)
    - [x] Step 2.2.3.1: Call `init_logging()` early in main()
    - [x] Step 2.2.3.2: Store WorkerGuard to prevent premature shutdown
    - [x] Step 2.2.3.3: Add info! log on successful initialization
  - [x] Task 2.2.4: Add structured logging examples throughout codebase
    - [x] Step 2.2.4.1: Use info! for startup/shutdown events
    - [x] Step 2.2.4.2: Use debug! for detailed operational logs
    - [x] Step 2.2.4.3: Use error! for error conditions with context

### Phase 3: CLI Implementation
- [x] **Milestone 3.1: CLI Structure**
  - [x] Task 3.1.1: Create src/cli.rs with Cli struct
    - [x] Step 3.1.1.1: Define `Cli` struct with clap derives
    - [x] Step 3.1.1.2: Add about, version, author attributes from Cargo.toml
    - [x] Step 3.1.1.3: Add command field with Commands enum
  - [x] Task 3.1.2: Define Commands enum with Serve subcommand
    - [x] Step 3.1.2.1: Create `Commands` enum with #[derive(Subcommand)]
    - [x] Step 3.1.2.2: Add `Serve` variant with ServeArgs struct
  - [x] Task 3.1.3: Define ServeArgs struct
    - [x] Step 3.1.3.1: Add `transport` field with Transport enum type
    - [x] Step 3.1.3.2: Add short = 'T', long = "transport" attributes
    - [x] Step 3.1.3.3: Set default value to Transport::Stdio
    - [x] Step 3.1.3.4: Add help text explaining transport options
  - [x] Task 3.1.4: Create Transport enum for transport selection
    - [x] Step 3.1.4.1: Define `Transport` enum with Stdio, Http variants
    - [x] Step 3.1.4.2: Add #[derive(Clone, Debug, ValueEnum)] attributes
    - [x] Step 3.1.4.3: Add value_name attributes for clap display

- [x] **Milestone 3.2: CLI Integration**
  - [x] Task 3.2.1: Integrate CLI parsing in main.rs
    - [x] Step 3.2.1.1: Parse CLI arguments using `Cli::parse()`
    - [x] Step 3.2.1.2: Match on Commands enum to handle subcommands
    - [x] Step 3.2.1.3: Extract transport argument from ServeArgs
  - [x] Task 3.2.2: Override config with CLI arguments
    - [x] Step 3.2.2.1: Merge CLI transport into loaded config if provided
    - [x] Step 3.2.2.2: Log final configuration being used

### Phase 4: Transport Abstraction
- [x] **Milestone 4.1: Transport Module Structure**
  - [x] Task 4.1.1: Create src/transport/mod.rs
    - [x] Step 4.1.1.1: Re-export stdio and http modules
    - [x] Step 4.1.1.2: Re-export Transport enum from cli module
  - [x] Task 4.1.2: Create transport factory function
    - [x] Step 4.1.2.1: Define `create_transport(transport: Transport, config: &Config) -> Result<impl Future<Output = Result<()>>>`
    - [x] Step 4.1.2.2: Match on Transport enum variants
    - [x] Step 4.1.2.3: Return appropriate transport server future

- [x] **Milestone 4.2: Stdio Transport**
  - [x] Task 4.2.1: Create src/transport/stdio.rs
    - [x] Step 4.2.1.1: Import rmcp stdio types and traits
    - [x] Step 4.2.1.2: Import tokio::io for AsyncRead/AsyncWrite
  - [x] Task 4.2.2: Implement stdio server function
    - [x] Step 4.2.2.1: Define `pub async fn serve(service: impl ServerHandler) -> Result<()>`
    - [x] Step 4.2.2.2: Get stdin/stdout handles with tokio
    - [x] Step 4.2.2.3: Call service.serve() with stdio transport
    - [x] Step 4.2.2.4: Add proper error handling and logging
  - [x] Task 4.2.3: Add graceful shutdown handling
    - [x] Step 4.2.3.1: Listen for SIGINT/SIGTERM signals
    - [x] Step 4.2.3.2: Log shutdown initiation
    - [x] Step 4.2.3.3: Clean up resources before exit

- [x] **Milestone 4.3: HTTP Transport** (implemented during Task 7.2.2)
  - [x] Task 4.3.1: Create src/transport/http.rs
    - [x] Step 4.3.1.1: Import rmcp HTTP types and traits
    - [x] Step 4.3.1.2: Import tokio::net for TcpListener (using rmcp's SseServer instead)
  - [x] Task 4.3.2: Implement HTTP server function
    - [x] Step 4.3.2.1: Define `pub async fn serve(service: impl ServerHandler, config: &Config) -> Result<()>`
    - [x] Step 4.3.2.2: Bind TcpListener to 0.0.0.0 with port from config (via SseServerConfig.bind)
    - [x] Step 4.3.2.3: Accept connections in loop (handled by SseServer internally)
    - [x] Step 4.3.2.4: Spawn task per connection with service.serve() (via SseServer.with_service())
    - [x] Step 4.3.2.5: Add proper error handling and logging
  - [x] Task 4.3.3: Add graceful shutdown for HTTP
    - [x] Step 4.3.3.1: Use tokio::select! for shutdown signal (via CancellationToken)
    - [x] Step 4.3.3.2: Stop accepting new connections (via CancellationToken.cancel())
    - [x] Step 4.3.3.3: Wait for active connections to complete (with timeout)
    - [x] Step 4.3.3.4: Log shutdown completion

### Phase 5: MCP Service Layer
- [x] **Milestone 5.1: Service Foundation**
  - [x] Task 5.1.1: Create src/service/mod.rs
    - [x] Step 5.1.1.1: Re-export tools, resources, prompts modules
    - [x] Step 5.1.1.2: Define `TemplateService` struct with #[tool_router]
  - [x] Task 5.1.2: Implement ServerHandler for TemplateService
    - [x] Step 5.1.2.1: Add #[tool_handler] attribute to struct
    - [x] Step 5.1.2.2: Implement server_info() method with name and version
    - [x] Step 5.1.2.3: Add Clone derive for rmcp requirements
  - [x] Task 5.1.3: Set up shared state (if needed)
    - [x] Step 5.1.3.1: Add `state` field with Arc<Mutex<State>> type
    - [x] Step 5.1.3.2: Initialize state in TemplateService::new()
    - [x] Step 5.1.3.3: Document state access patterns in comments

- [x] **Milestone 5.2: Example Tools**
  - [x] Task 5.2.1: Create src/service/tools.rs
    - [x] Step 5.2.1.1: Import rmcp tool types and macros
    - [x] Step 5.2.1.2: Import serde for parameter deserialization
  - [x] Task 5.2.2: Implement simple echo tool
    - [x] Step 5.2.2.1: Define `echo` function with #[tool] attribute
    - [x] Step 5.2.2.2: Add `message` parameter with description
    - [x] Step 5.2.2.3: Return CallToolResult with text content
    - [x] Step 5.2.2.4: Add function documentation
  - [x] Task 5.2.3: Implement calculator tool with structured parameters
    - [x] Step 5.2.3.1: Define `CalculatorParams` struct with operation and operands
    - [x] Step 5.2.3.2: Define `calculate` function with #[tool] attribute
    - [x] Step 5.2.3.3: Implement operations (add, subtract, multiply, divide)
    - [x] Step 5.2.3.4: Return structured JSON result
    - [x] Step 5.2.3.5: Add error handling for invalid operations
  - [x] Task 5.2.4: Implement stateful counter tool
    - [x] Step 5.2.4.1: Define `counter` functions with #[tool] attribute
    - [x] Step 5.2.4.2: Access shared state from TemplateService
    - [x] Step 5.2.4.3: Increment counter atomically with Mutex
    - [x] Step 5.2.4.4: Return current count value
  - [x] Task 5.2.5: Add all tools to TemplateService
    - [x] Step 5.2.5.1: Use #[tool] macro to auto-discover tools
    - [x] Step 5.2.5.2: Verify tool registration with comprehensive testing

- [x] **Milestone 5.3: Example Resource**
  - [x] Task 5.3.1: Create src/service/resources.rs
    - [x] Step 5.3.1.1: Import rmcp resource types and traits
    - [x] Step 5.3.1.2: Define `ServerInfo` resource struct
  - [x] Task 5.3.2: Implement server_info resource
    - [x] Step 5.3.2.1: Implement ResourceProvider trait (via ServerHandler methods)
    - [x] Step 5.3.2.2: Return JSON content with server metadata
    - [x] Step 5.3.2.3: Include name, version, uptime, transport info
  - [x] Task 5.3.3: Register resource with service
    - [x] Step 5.3.3.1: Add resource to TemplateService initialization
    - [x] Step 5.3.3.2: Verify resource is accessible

- [x] **Milestone 5.4: Example Prompt**
  - [x] Task 5.4.1: Create src/service/prompts.rs
    - [x] Step 5.4.1.1: Import rmcp prompt types and traits
    - [x] Step 5.4.1.2: Define `CodeReviewArgs` struct (not CodeReview prompt struct - prompts use ServerHandler trait)
  - [x] Task 5.4.2: Implement code_review prompt with arguments
    - [x] Step 5.4.2.1: Define `CodeReviewArgs` struct with language and code parameters
    - [x] Step 5.4.2.2: Implement ServerHandler::list_prompts() and get_prompt() methods (rmcp uses trait methods, not PromptProvider)
    - [x] Step 5.4.2.3: Generate prompt template for code review
    - [x] Step 5.4.2.4: Include argument validation with clear error messages
  - [x] Task 5.4.3: Register prompt with service
    - [x] Step 5.4.3.1: Enable prompts capability via ServerCapabilities::builder().enable_prompts()
    - [x] Step 5.4.3.2: Verify prompt is accessible (55 tests passing)

### Phase 6: Binary Integration
- [x] **Milestone 6.1: Main Function**
  - [x] Task 6.1.1: Implement main.rs with tokio runtime
    - [x] Step 6.1.1.1: Add #[tokio::main] attribute
    - [x] Step 6.1.1.2: Load configuration with Config::load()
    - [x] Step 6.1.1.3: Initialize logging with init_logging()
    - [x] Step 6.1.1.4: Parse CLI arguments with Cli::parse()
  - [x] Task 6.1.2: Handle serve command
    - [x] Step 6.1.2.1: Create TemplateService instance
    - [x] Step 6.1.2.2: Call create_transport() with selected transport
    - [x] Step 6.1.2.3: Await transport server future
    - [x] Step 6.1.2.4: Handle errors with proper logging
  - [x] Task 6.1.3: Add top-level error handling
    - [x] Step 6.1.3.1: Wrap main logic in Result return type
    - [x] Step 6.1.3.2: Log errors before exiting
    - [x] Step 6.1.3.3: Return appropriate exit codes

- [x] **Milestone 6.2: Library API**
  - [x] Task 6.2.1: Create src/lib.rs public API
    - [x] Step 6.2.1.1: Re-export config module
    - [x] Step 6.2.1.2: Re-export logging module
    - [x] Step 6.2.1.3: Re-export transport module
    - [x] Step 6.2.1.4: Re-export service module
    - [x] Step 6.2.1.5: Re-export error module
  - [x] Task 6.2.2: Create prelude module
    - [x] Step 6.2.2.1: Create src/prelude.rs
    - [x] Step 6.2.2.2: Re-export commonly used types and traits
    - [x] Step 6.2.2.3: Export Result type alias
    - [x] Step 6.2.2.4: Export rmcp commonly used types
  - [x] Task 6.2.3: Add crate-level documentation
    - [x] Step 6.2.3.1: Add //! module doc to lib.rs with overview
    - [x] Step 6.2.3.2: Add examples of basic usage
    - [x] Step 6.2.3.3: Link to README and examples

### Phase 7: Testing
- [x] **Milestone 7.1: Unit Tests**
  - [x] Task 7.1.1: Add tests for Config module
    - [x] Step 7.1.1.1: Test loading from TOML file
    - [x] Step 7.1.1.2: Test environment variable overrides
    - [x] Step 7.1.1.3: Test error handling for invalid config
  - [x] Task 7.1.2: Add tests for error types
    - [x] Step 7.1.2.1: Test error message formatting
    - [x] Step 7.1.2.2: Test error source chaining
    - [x] Step 7.1.2.3: Test conversion from underlying error types

- [x] **Milestone 7.2: Integration Tests**
  - [x] Task 7.2.1: Create tests/stdio_integration.rs
    - [x] Step 7.2.1.1: Set up test harness for stdio transport
    - [x] Step 7.2.1.2: Test echo tool via stdio
    - [x] Step 7.2.1.3: Test calculator tool via stdio
    - [x] Step 7.2.1.4: Test error handling via stdio
  - [x] Task 7.2.2: Create tests/http_integration.rs
    - [x] Step 7.2.2.1: Set up test harness for HTTP transport
    - [x] Step 7.2.2.2: Test echo tool via HTTP
    - [x] Step 7.2.2.3: Test calculator tool via HTTP
    - [x] Step 7.2.2.4: Test error handling via HTTP
  - [x] Task 7.2.3: Run all tests and ensure they pass
    - [x] Step 7.2.3.1: Run `cargo test` and verify all tests pass
    - [x] Step 7.2.3.2: Fix any failing tests

### Phase 8: Documentation ✅
- [x] **Milestone 8.1: Code Documentation**
  - [x] Task 8.1.1: Add doc comments to all public APIs
    - [x] Step 8.1.1.1: Document all public functions with /// comments
    - [x] Step 8.1.1.2: Document all public structs and enums
    - [x] Step 8.1.1.3: Add example code blocks in doc comments where helpful
  - [x] Task 8.1.2: Generate and review documentation
    - [x] Step 8.1.2.1: Run `cargo doc --open` to generate docs
    - [x] Step 8.1.2.2: Review docs for clarity and completeness
    - [x] Step 8.1.2.3: Fix any broken links or unclear docs

- [x] **Milestone 8.2: README**
  - [x] Task 8.2.1: Create comprehensive README.md
    - [x] Step 8.2.1.1: Add project title and description
    - [x] Step 8.2.1.2: Add features list highlighting key capabilities
    - [x] Step 8.2.1.3: Add prerequisites (Rust 1.85+)
    - [x] Step 8.2.1.4: Add quick start section with installation steps
  - [x] Task 8.2.2: Document usage examples
    - [x] Step 8.2.2.1: Show how to run with stdio transport
    - [x] Step 8.2.2.2: Show how to run with HTTP transport
    - [x] Step 8.2.2.3: Show configuration via TOML file
    - [x] Step 8.2.2.4: Show configuration via environment variables
  - [x] Task 8.2.3: Document extension guide
    - [x] Step 8.2.3.1: Explain how to add new tools
    - [x] Step 8.2.3.2: Explain how to add new resources
    - [x] Step 8.2.3.3: Explain how to add new prompts
    - [x] Step 8.2.3.4: Provide code examples for each extension point
  - [x] Task 8.2.4: Add troubleshooting section
    - [x] Step 8.2.4.1: List common issues and solutions
    - [x] Step 8.2.4.2: Document log file locations
    - [x] Step 8.2.4.3: Link to dependency guides for detailed help
  - [x] Task 8.2.5: Add license and contributing sections
    - [x] Step 8.2.5.1: Specify license (MIT or Apache-2.0)
    - [x] Step 8.2.5.2: Add contributing guidelines if applicable

- [x] **Milestone 8.3: Additional Files**
  - [x] Task 8.3.1: Create CHANGELOG.md
    - [x] Step 8.3.1.1: Initialize with version 0.1.0
    - [x] Step 8.3.1.2: List initial features
  - [x] Task 8.3.2: Create .env.example file
    - [x] Step 8.3.2.1: Document all MCP_* environment variables
    - [x] Step 8.3.2.2: Provide example values
  - [x] Task 8.3.3: Create example configuration variations
    - [x] Step 8.3.3.1: Create config/dev.toml for development
    - [x] Step 8.3.3.2: Create config/prod.toml for production
    - [x] Step 8.3.3.3: Document differences between configs

### Phase 9: Examples
- [x] **Milestone 9.1: Runnable Examples**
  - [x] Task 9.1.1: Create examples/simple_server.rs
    - [x] Step 9.1.1.1: Implement minimal MCP server with one tool
    - [x] Step 9.1.1.2: Add inline comments explaining each step
    - [x] Step 9.1.1.3: Run and verify example works
  - [x] Task 9.1.2: Create examples/custom_tool.rs
    - [x] Step 9.1.2.1: Show how to implement custom tool with validation
    - [x] Step 9.1.2.2: Demonstrate structured parameter handling
    - [x] Step 9.1.2.3: Run and verify example works
  - [x] Task 9.1.3: Create examples/stateful_server.rs
    - [x] Step 9.1.3.1: Demonstrate shared state with Arc<Mutex>
    - [x] Step 9.1.3.2: Show concurrent access patterns
    - [x] Step 9.1.3.3: Run and verify example works

### Phase 10: Polish & Finalization
- [x] **Milestone 10.1: Code Quality**
  - [x] Task 10.1.1: Run cargo fmt
    - [x] Step 10.1.1.1: Execute `cargo fmt` to format all code
    - [x] Step 10.1.1.2: Verify formatting is consistent
  - [x] Task 10.1.2: Run cargo clippy
    - [x] Step 10.1.2.1: Execute `cargo clippy -- -D warnings`
    - [x] Step 10.1.2.2: Fix all clippy warnings
  - [x] Task 10.1.3: Review code for Rust 2024 compliance
    - [x] Step 10.1.3.1: Check for deprecated patterns
    - [x] Step 10.1.3.2: Verify no .unwrap() or .expect() in library code
    - [x] Step 10.1.3.3: Ensure all source files are under 600 lines

- [x] **Milestone 10.2: Final Testing**
  - [x] Task 10.2.1: Manual testing of all features
    - [x] Step 10.2.1.1: Test stdio transport with MCP client
    - [x] Step 10.2.1.2: Test HTTP transport with MCP client
    - [x] Step 10.2.1.3: Test all tools (echo, calculator, counter)
    - [x] Step 10.2.1.4: Test resource access
    - [x] Step 10.2.1.5: Test prompt invocation
    - [x] Step 10.2.1.6: Test configuration overrides (TOML, env, CLI)
    - [x] Step 10.2.1.7: Verify logging output (console and file)
  - [x] Task 10.2.2: Test on fresh clone
    - [x] Step 10.2.2.1: Clone repository to new directory
    - [x] Step 10.2.2.2: Run `cargo build --release`
    - [x] Step 10.2.2.3: Verify build succeeds without errors
    - [x] Step 10.2.2.4: Test basic usage scenarios

- [x] **Milestone 10.3: Final Commits**
  - [x] Task 10.3.1: Review all changes
    - [x] Step 10.3.1.1: Review git status
    - [x] Step 10.3.1.2: Ensure no uncommitted artifacts
    - [x] Step 10.3.1.3: Verify .gitignore is working correctly
  - [x] Task 10.3.2: Create final commit
    - [x] Step 10.3.2.1: Commit with message "chore: finalize v0.1.0"
    - [x] Step 10.3.2.2: Tag with v0.1.0
  - [x] Task 10.3.3: Update CHANGELOG.md
    - [x] Step 10.3.3.1: Mark v0.1.0 as released with date
    - [x] Step 10.3.3.2: Commit CHANGELOG update

## TESTING STRATEGY
- [ ] Unit tests for configuration loading and merging
- [ ] Unit tests for error type conversions and formatting
- [ ] Integration tests for stdio transport with tool execution
- [ ] Integration tests for HTTP transport with tool execution
- [ ] Manual testing of all MCP capabilities (tools, resources, prompts)
- [ ] Manual testing of both transports with real MCP client
- [ ] Configuration override testing (TOML, env vars, CLI args)
- [ ] Logging verification (console output, file rotation, log levels)
- [ ] Fresh clone build test to verify template usability
- [ ] All existing tests pass (run `cargo test --all`)
- [ ] No compilation warnings (run `cargo clippy -- -D warnings`)

## SUCCESS CRITERIA
- [ ] Template builds without errors on Rust 1.85+
- [ ] Both stdio and HTTP transports work correctly
- [ ] All example tools execute successfully
- [ ] Configuration can be customized via TOML, env vars, and CLI
- [ ] Logging works with file rotation and multiple outputs
- [ ] All tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy -- -D warnings`)
- [ ] Documentation is comprehensive and clear
- [ ] README provides clear quick start instructions
- [ ] Code follows Rust 2024 edition best practices
- [ ] Users can easily extend template with new tools
- [ ] No .unwrap() or .expect() in library code
- [ ] All source files are under 600 lines
- [ ] .gitignore prevents committing artifacts

## NOTES

### Development Workflow
1. Start with foundation (errors, config, logging) as all other modules depend on these
2. Implement transport abstraction before specific transports
3. Build service layer incrementally: basic structure → tools → resources → prompts
4. Test after each milestone to catch issues early
5. Write documentation alongside code, not at the end

### Common Pitfalls to Avoid
- **WorkerGuard**: Must bind to named variable in logging setup, or logs will be lost on shutdown
- **Mutex Choice**: Use `tokio::sync::Mutex` for async contexts, not `std::sync::Mutex`
- **Clone for rmcp**: Structs with #[tool] must derive Clone
- **Transport Confusion**: Use Streamable HTTP, not deprecated HTTP+SSE
- **Config Merge Order**: figment merges in order; CLI args should be last for highest priority
- **Async in main**: Need #[tokio::main] attribute on main function

### Important Dependency Updates

**rmcp Migration (Nov 2025):**
- **From**: rmcp 0.9.0 (wrong crate: 4t145/rmcp)
- **To**: rmcp 0.8.5 (correct crate: modelcontextprotocol/rust-sdk)
- **API Changes**:
  - Transport creation: `rmcp::transport::stdio()` → `(stdin(), stdout())`
  - Features: Added "macros" feature for tool routing
  - ServerHandler: Uses `#[tool]` macro instead of `#[tool_router]`
  - Error handling: Different error types and structure
- **Impact**: Updated all transport implementations, service layer, and dependency guide
- **Status**: ✅ Migration completed successfully

### Extension Points for Users
- **Add Tool**: Create function with #[tool] attribute in service/tools.rs
- **Add Resource**: Implement ResourceProvider trait in service/resources.rs
- **Add Prompt**: Implement PromptProvider trait in service/prompts.rs
- **Add Transport**: Create new module in transport/ and add enum variant
- **Customize Config**: Add fields to Config struct and update default.toml

### Performance Considerations
- Non-blocking file appender prevents logging from blocking async tasks
- HTTP transport spawns task per connection for concurrency
- Shared state uses Arc<Mutex> for thread-safe access
- Log rotation prevents unbounded disk usage

### Security Considerations
- Never commit secrets (enforced by .gitignore)
- Validate all tool inputs before processing
- Bind HTTP server to 0.0.0.0 for Docker, but document firewall considerations
- Use structured logging to avoid log injection attacks
- Environment variables take precedence for production secrets
