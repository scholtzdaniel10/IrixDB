//! IrixDB — local-first document database server.
//!
//! Binary entrypoint: CLI dispatch and server bootstrap.

use clap::Parser;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod server;

use crate::cli::Cli;
use crate::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("irix=info".parse()?))
        .init();

    let cli = Cli::parse();
    let config = Config::load(cli.config_path())?;

    match cli {
        Cli::Init { .. } => cli::cmd_init(&config)?,
        Cli::Dev { .. } => server::run_dev(config).await?,
        Cli::Start { .. } => server::run(config).await?,
        Cli::Snapshot { path, .. } => cli::cmd_snapshot(&config, path)?,
        Cli::Restore { path, .. } => cli::cmd_restore(&config, path)?,
    }

    Ok(())
}
