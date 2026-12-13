use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version: String,
    pub title: String,
    pub notes: Vec<String>,
}

impl Default for VersionInfo {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            title: "Release notes unavailable".to_string(),
            notes: vec!["Could not load version.json".to_string()],
        }
    }
}

#[derive(Debug, Clone)]
pub struct LauncherStats {
    pub version: String,
    pub launch_count: u64,
    pub favorite_version: String,
    pub playtime_hours: f32,
    pub binary_size_kb: u64,
    pub db_size_kb: u64,
    pub binary_hash: String,
}

impl LauncherStats {
    // Collect runtime host statistics and binary integrity info
    pub fn collect() -> Self {
        let binary_path = std::env::current_exe().ok();
        
        let binary_size_kb = binary_path
            .as_ref()
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len() / 1024)
            .unwrap_or(0);

        let binary_hash = binary_path
            .as_ref()
            .and_then(|p| calculate_sha256(p).ok())
            .unwrap_or_else(|| "UNAVAILABLE".to_string());

        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            launch_count: 1,
            favorite_version: "1.20.4".to_string(),
            playtime_hours: 0.0,
            binary_size_kb,
            db_size_kb: 12,
            binary_hash,
        }
    }
}

// Read version.json from the project root
pub fn load_version_info() -> VersionInfo {
    let path = Path::new("version.json");
    if let Ok(mut file) = File::open(path) {
        let mut content = String::new();
        if file.read_to_string(&mut content).is_ok() {
            if let Ok(info) = serde_json::from_str(&content) {
                return info;
            }
        }
    }
    VersionInfo::default()
}

// Compute real SHA-256 of the current binary file
fn calculate_sha256(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];

    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }

    Ok(hex::encode(hasher.finalize()))
}