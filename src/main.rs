use clap::Parser;
use rmcp::{transport::stdio, ServiceExt};

#[derive(Parser)]
#[command(
    version,
    about = "1C Designer XML and BSL over MCP stdio",
    after_help = "Use trusted files only. Environment: CF_UNWRAPPER_MCP_TEMP_DIR, CF_UNWRAPPER_MCP_MAX_AGE_HOURS, RUST_LOG"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<cf_unwrapper_mcp::cli::Command>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if let Some(cmd) = Cli::parse().command {
        return cmd.run();
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    let service = cf_unwrapper_mcp::Server::new()?.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
