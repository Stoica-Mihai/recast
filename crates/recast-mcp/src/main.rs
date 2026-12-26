//! `recast-mcp` - Model Context Protocol server exposing recast's
//! rewrite engine to MCP-aware agents.
//!
//! Speaks JSON-RPC over stdio per MCP convention. Bundles `recast-core`
//! as a library - no subprocess hop, no CLI string assembly on the
//! agent side, no version skew between client and engine.

mod arguments;
mod parameters;
mod server;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use recast_core::AllowedRoots;
use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::EnvFilter;

use crate::server::RecastServer;

/// Rewrite and search many files at once, as an MCP server on stdin and stdout.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Read and write only in this folder. Give it once for each folder.
    /// Without it every path is allowed.
    #[arg(long, value_name = "DIR")]
    root: Vec<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let allowed_roots = AllowedRoots::new(&Cli::parse().root).context("--root cannot be used")?;

    // Logs go to stderr so they don't pollute the JSON-RPC framing on
    // stdout that the MCP client is parsing.
    tracing_subscriber::fmt()
        .with_env_filter(
            // Without `RUST_LOG`, or with one that is not valid.
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    tracing::info!("recast-mcp starting");

    let service = RecastServer::new(allowed_roots).serve(stdio()).await.inspect_err(|e| {
        tracing::error!("rmcp serve failed: {e:?}");
    })?;

    service.waiting().await?;
    Ok(())
}
