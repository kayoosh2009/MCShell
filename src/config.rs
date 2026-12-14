use serde::{Deserialize, Serialize};
use std::fs;

const CONFIG_FILE: &str = "mcshell_config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub username: String,
    pub selected_version: Option<String>,
}

impl AppConfig {
    // Load config from disk or return None if missing/corrupt
    pub fn load() -> Option<Self> {
        let content = fs::read_to_string(CONFIG_FILE).ok()?;
        serde_json::from_str(&content).ok()
    }

    // Persist configuration to disk
    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(CONFIG_FILE, json);
        }
    }
}