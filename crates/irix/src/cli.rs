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

    /// Promote a user to admin role (requires existing admin or direct access)
    User {
        #[command(subcommand)]
        command: UserCommands,
    },
}

#[derive(Subcommand)]
pub enum UserCommands {
    /// Promote a user to admin role
    Promote {
        email: String,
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
            Commands::User { .. } => "user",
        }
    }
}

pub fn cmd_init(config: &Config) -> anyhow::Result<()> {
    let dir = config.data_dir().parent().unwrap_or(std::path::Path::new(".irix"));
    std::fs::create_dir_all(dir)?;
    std::fs::create_dir_all(config.data_dir())?;
    
    // Create config file if it doesn't exist
    let config_path = dir.join("config.toml");
    if !config_path.exists() {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let secret: String = (0..64)
            .map(|_| rng.sample(rand::distributions::Alphanumeric) as char)
            .collect();
        
        let config_content = format!(
            r#"[server]
bind = "127.0.0.1:4123"

[data]
dir = ".irix/data"

[auth]
# JWT secret (generated automatically)
# Keep this secret secure! Can also be set via IRIX_JWT_SECRET env var
jwt_secret = "{}"
"#,
            secret
        );
        std::fs::write(&config_path, config_content)?;
        tracing::info!("Created config file at {}", config_path.display());
    }
    
    tracing::info!("Initialized IrixDB at {}", config.data_dir().display());
    tracing::info!("Config: {}", config_path.display());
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

pub fn cmd_user_promote(config: &Config, email: String) -> anyhow::Result<()> {
    let email = email.trim().to_lowercase();
    let mut store = irix_db::Store::open(config.data_dir().as_path())?;
    let col = store.collection("_users");
    let doc = match col.get(&email) {
        Some(d) => d,
        None => {
            tracing::error!("User not found: {}", email);
            return Err(anyhow::anyhow!("User not found"));
        }
    };
    let mut user_doc = doc.as_value().clone();
    if let Some(obj) = user_doc.as_object_mut() {
        let roles = obj
            .get("roles")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_else(|| serde_json::json!([]).as_array().unwrap().clone());
        let mut roles_vec: Vec<String> = roles
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect();
        if !roles_vec.contains(&"admin".to_string()) {
            roles_vec.push("admin".to_string());
            obj.insert(
                "roles".to_string(),
                serde_json::Value::Array(
                    roles_vec
                        .into_iter()
                        .map(|r| serde_json::Value::String(r))
                        .collect(),
                ),
            );
            let updated_doc = irix_db::Document::new(user_doc);
            store.insert_document("_users", updated_doc)?;
            tracing::info!("Promoted {} to admin", email);
        } else {
            tracing::info!("{} is already an admin", email);
        }
    }
    Ok(())
}
