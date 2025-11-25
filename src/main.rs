use clap::Parser;
use rmcp_starter_template::{
    Config, Result,
    cli::Transport,
    cli::{Cli, Commands},
    logging,
    service::TemplateService,
    transport,
};
use tracing::info;

fn main() -> Result<()> {
    // Load configuration from TOML file and environment variables
    let mut config = Config::load()?;

    // Parse CLI arguments
    let cli = Cli::parse();

    // Override config with CLI arguments (CLI has highest priority)
    match cli.command {
        Commands::Serve(args) => {
            // Only override transport if explicitly provided via CLI
            if let Some(transport) = args.transport {
                config.transport.default = transport.as_str().to_string();
            }
        }
    }

    // CRITICAL: When using stdio transport, console logging MUST be disabled
    // because stdout is used for MCP protocol communication.
    // Force file-only logging for stdio transport.
    if config.transport.default == "stdio" {
        config.logging.targets = "file".to_string();
    }

    // Initialize logging system - MUST store guard in named variable!
    let _guard = logging::init_logging(&config.logging)?;

    // Log successful initialization with structured fields
    info!(
        event = "startup",
        server_name = %config.server.name,
        version = %config.server.version,
        transport = %config.transport.default,
        log_level = %config.logging.level,
        log_targets = %config.logging.targets,
        "MCP Server starting"
    );

    // Create the MCP service with configured transport type
    let transport_type = config.transport.default.as_str();
    let service = TemplateService::with_transport(transport_type);
    let transport_future = transport::create_transport(
        match transport_type {
            "stdio" => Transport::Stdio,
            "http" => Transport::Http,
            _ => Transport::Stdio, // Default fallback
        },
        &config,
        service,
    )?;

    // Run the transport server
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(transport_future)
}
