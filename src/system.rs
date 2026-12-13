use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum OsType {
    Windows,
    Linux,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct SystemContext {
    pub os: OsType,
    pub os_name: String,
    pub minecraft_dir: PathBuf,
}

impl SystemContext {
    pub fn detect() -> Self {
        let (os, os_name) = match std::env::consts::OS {
            "windows" => (OsType::Windows, "Windows".to_string()),
            "linux" => (OsType::Linux, "Linux".to_string()),
            other => (OsType::Unknown, other.to_string()),
        };

        let minecraft_dir = Self::default_minecraft_dir(&os);

        Self {
            os,
            os_name,
            minecraft_dir,
        }
    }

    // Resolve default data directory per target OS
    fn default_minecraft_dir(os: &OsType) -> PathBuf {
        match os {
            OsType::Windows => dirs::data_dir()
                .map(|p| p.join(".minecraft"))
                .unwrap_or_else(|| PathBuf::from("C:\\.minecraft")),
            OsType::Linux => dirs::home_dir()
                .map(|p| p.join(".minecraft"))
                .unwrap_or_else(|| PathBuf::from("~/.minecraft")),
            OsType::Unknown => dirs::home_dir()
                .map(|p| p.join(".minecraft"))
                .unwrap_or_else(|| PathBuf::from(".minecraft")),
        }
    }

    pub fn classpath_separator(&self) -> &'static str {
        match self.os {
            OsType::Windows => ";",
            _ => ":",
        }
    }

    // Discover installed Minecraft versions inside .minecraft/versions
    pub fn scan_installed_versions(&self) -> Vec<String> {
        let versions_dir = self.minecraft_dir.join("versions");
        let mut versions = Vec::new();

        if let Ok(entries) = std::fs::read_dir(versions_dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        if let Some(name) = entry.file_name().to_str() {
                            versions.push(name.to_string());
                        }
                    }
                }
            }
        }

        versions.sort_by(|a, b| b.cmp(a));
        versions
    }
}