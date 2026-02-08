use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::kicad;

#[derive(Debug, Clone)]
pub struct Config {
    /// The path to watch for downloaded components
    pub watch_dir: PathBuf,

    /// The name of the library
    pub name: String,

    /// The path to the KiCad library to update with downloaded components.
    pub kicad: Option<kicad::Config>,
}

const DEFAULT_NAME: &str = "SamacSys";

impl Default for Config {
    fn default() -> Self {
        Self {
            watch_dir: default_watch_dir(),
            kicad: None,
            name: DEFAULT_NAME.to_string(),
        }
    }
}

impl Config {
    pub async fn read_from_file(path: &Path) -> anyhow::Result<Self> {
        let config = tokio::fs::read_to_string(path)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to read config file {path:?}: {:?}", e))?;
        let config: TomlConfig = toml::from_str(&config)
            .map_err(|e| anyhow::anyhow!("Failed to parse config file {path:?}: {:?}", e))?;

        Ok(Self {
            watch_dir: config.watch_dir.unwrap_or_else(default_watch_dir),
            kicad: config.kicad,
            name: config.name.unwrap_or_else(|| DEFAULT_NAME.to_string()),
        })
    }
}

fn default_watch_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| PathBuf::from("."))
}

#[derive(Debug, Deserialize)]
struct TomlConfig {
    /// The path to watch for downloaded components
    watch_dir: Option<PathBuf>,
    /// Configuration for the KiCad library to update with downloaded components
    kicad: Option<kicad::Config>,
    /// The name of the library
    name: Option<String>,
}
