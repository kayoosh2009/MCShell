use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub versions: Vec<MojangVersionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MojangVersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderType {
    Vanilla,
    Fabric,
    Forge,
}

impl LoaderType {
    pub const ALL: [LoaderType; 3] = [LoaderType::Vanilla, LoaderType::Fabric, LoaderType::Forge];
}

impl std::fmt::Display for LoaderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoaderType::Vanilla => write!(f, "Vanilla"),
            LoaderType::Fabric => write!(f, "Fabric"),
            LoaderType::Forge => write!(f, "Forge"),
        }
    }
}

// Infer required Java runtime environment and approximate disk footprint
pub fn estimate_version_meta(id: &str) -> (&'static str, &'static str) {
    let java = if id.starts_with("1.21") || id.starts_with("1.20.5") || id.starts_with("1.20.6") {
        "Java 21"
    } else if id.starts_with("1.18") || id.starts_with("1.19") || id.starts_with("1.20") {
        "Java 17"
    } else if id.starts_with("1.17") {
        "Java 16"
    } else {
        "Java 8"
    };

    let size = if id.starts_with("1.2") {
        "~580 MB"
    } else if id.starts_with("1.1") {
        "~440 MB"
    } else {
        "~260 MB"
    };

    (size, java)
}

// Fetch official Mojang version manifest asynchronously
pub async fn fetch_version_manifest() -> Result<VersionManifest, String> {
    let url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    let resp = reqwest::get(url)
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    resp.json::<VersionManifest>()
        .await
        .map_err(|e| format!("Parse error: {}", e))
}