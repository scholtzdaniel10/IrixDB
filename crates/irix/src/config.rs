//! Configuration loading — data dir, bind address, auth settings.

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Config {
    pub server: Option<ServerConfig>,
    pub data: Option<DataConfig>,
    pub auth: Option<AuthConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub bind: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DataConfig {
    pub dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthConfig {
    /// JWT signing secret (required for auth). Overridden by IRIX_JWT_SECRET env.
    pub jwt_secret: Option<String>,
}

impl Config {
    /// Load config from optional path; merge with defaults.
    pub fn load(path: Option<PathBuf>) -> anyhow::Result<Self> {
        let path = path
            .or_else(|| Some(PathBuf::from(".irix/config.toml")))
            .filter(|p| p.exists());
        let mut config: Config = if let Some(p) = path {
            let s = std::fs::read_to_string(p)?;
            toml::from_str(&s).unwrap_or_default()
        } else {
            Config::default()
        };
        if config.data.is_none() {
            config.data = Some(DataConfig {
                dir: Some(PathBuf::from(".irix/data")),
            });
        }
        Ok(config)
    }

    pub fn data_dir(&self) -> PathBuf {
        self.data
            .as_ref()
            .and_then(|d| d.dir.clone())
            .unwrap_or_else(|| PathBuf::from(".irix/data"))
    }

    pub fn bind_addr(&self, default: &str) -> String {
        self.server
            .as_ref()
            .and_then(|s| s.bind.as_deref())
            .unwrap_or(default)
            .to_string()
    }

    /// JWT secret for signing/verifying tokens. From config or IRIX_JWT_SECRET env.
    pub fn jwt_secret(&self) -> Option<String> {
        std::env::var("IRIX_JWT_SECRET")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| self.auth.as_ref().and_then(|a| a.jwt_secret.clone()))
    }
}
