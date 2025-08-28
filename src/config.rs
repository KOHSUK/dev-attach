use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub default_ide: Option<String>,
    pub default_workspace_path: String,
    #[serde(default = "default_search_file_patterns")]
    pub search_file_patterns: Vec<String>,
    pub ide_commands: HashMap<String, String>,
}

fn default_search_file_patterns() -> Vec<String> {
    vec!["*.code-workspace".to_string()]
}

impl Default for Config {
    fn default() -> Self {
        let mut ide_commands = HashMap::new();
        ide_commands.insert("code".to_string(), "code --folder-uri".to_string());
        ide_commands.insert("cursor".to_string(), "cursor --folder-uri".to_string());

        Self {
            default_ide: None,
            default_workspace_path: "/app".to_string(),
            search_file_patterns: vec!["*.code-workspace".to_string()],
            ide_commands,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path();

        if !config_path.exists() {
            let default_config = Self::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content = std::fs::read_to_string(&config_path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path();

        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    pub fn get_config_path() -> PathBuf {
        // Check for local config first
        let local_config = PathBuf::from(".").join(".dev-attach").join("config.toml");
        if local_config.exists() {
            return local_config;
        }

        // Fall back to global config
        if let Ok(config_home) = std::env::var("XDG_CONFIG_HOME") {
            PathBuf::from(config_home)
                .join("dev-attach")
                .join("config.toml")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home)
                .join(".config")
                .join("dev-attach")
                .join("config.toml")
        } else {
            PathBuf::from(".").join("dev-attach-config.toml")
        }
    }
}
