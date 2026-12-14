use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use crate::system::SystemContext;

// Determine persistent system directory path for launcher configuration
fn config_path() -> PathBuf {
    let sys = SystemContext::detect();
    sys.minecraft_dir.join("mcshell_config.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub username: String,
    pub selected_version: Option<String>,
}

impl AppConfig {
    // Load config from OS data directory and clean up legacy project-root file
    pub fn load() -> Option<Self> {
        // Clean up legacy config left in working directory if present
        let _ = fs::remove_file("mcshell_config.json");

        let path = config_path();
        let content = fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    // Persist configuration to system directory
    pub fn save(&self) {
        let path = config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}