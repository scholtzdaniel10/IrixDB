//! CLI subcommands and argument parsing.

use crate::config::Config;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Parser)]
#[command(name = "irix")]
#[command(about = "IrixDB — local-first document database", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Config file path (default: .irix/config.toml or IRIX_CONFIG)
    #[arg(long, env = "IRIX_CONFIG", global = true)]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create .irix directory and default config
    Init {
        #[arg(long, default_value = ".irix")]
        dir: PathBuf,
    },

    /// Run server in development mode (local data dir, dev port)
    Dev {
        #[arg(long, default_value = "127.0.0.1:4123")]
        bind: String,
    },

    /// Run server in production mode
    Start {
        #[arg(long)]
        bind: Option<String>,
    },

    /// Create a snapshot of the database
    Snapshot {
        #[arg(default_value = "snapshot")]
        path: PathBuf,
    },

    /// Restore database from a snapshot
    Restore {
        path: PathBuf,
    },
}

impl Cli {
    pub fn config_path(&self) -> Option<PathBuf> {
        self.config.clone()
    }
}

impl Commands {
    pub fn as_ref(&self) -> &'static str {
        match self {
            Commands::Init { .. } => "init",
            Commands::Dev { .. } => "dev",
            Commands::Start { .. } => "start",
            Commands::Snapshot { .. } => "snapshot",
            Commands::Restore { .. } => "restore",
        }
    }
}

pub fn cmd_init(config: &Config) -> anyhow::Result<()> {
    let dir = config.data_dir().parent().unwrap_or(std::path::Path::new(".irix"));
    std::fs::create_dir_all(dir)?;
    std::fs::create_dir_all(config.data_dir())?;
    tracing::info!("Initialized IrixDB at {}", config.data_dir().display());
    Ok(())
}

pub fn cmd_snapshot(config: &Config, path: PathBuf) -> anyhow::Result<()> {
    let store = irix_db::Store::load_from_wal(config.data_dir().as_path())?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let out_dir = path.join(ts.to_string());
    std::fs::create_dir_all(&out_dir)?;
    irix_db::snapshot_save(&store, &out_dir)?;
    tracing::info!("Snapshot written to {}", out_dir.display());
    Ok(())
}

pub fn cmd_restore(config: &Config, path: PathBuf) -> anyhow::Result<()> {
    let store = irix_db::snapshot_load(&path)?;
    let data_dir = config.data_dir();
    std::fs::create_dir_all(&data_dir)?;
    let wal_dir = data_dir.join("wal");
    let mut wal = irix_db::Wal::open(&wal_dir)?;
    for name in store.collection_names() {
        let col = store.get_collection(name).ok_or_else(|| anyhow::anyhow!("missing collection {}", name))?;
        let docs = col.list(usize::MAX, 0);
        for (id, doc) in docs {
            wal.append(&irix_db::WalRecord::Put {
                col: name.clone(),
                id,
                doc: doc.as_value().clone(),
            })?;
        }
    }
    tracing::info!("Restored snapshot from {} into {}", path.display(), data_dir.display());
    Ok(())
}
