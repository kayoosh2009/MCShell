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