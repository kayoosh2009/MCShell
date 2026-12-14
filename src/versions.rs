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

#[derive(Debug, Clone, Deserialize)]
pub struct VersionPackage {
    pub downloads: Option<PackageDownloads>,
    #[serde(rename = "javaVersion")]
    pub java_version: Option<PackageJavaVersion>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageDownloads {
    pub client: Option<PackageDownloadItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageDownloadItem {
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageJavaVersion {
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

// Intelligent offline heuristic for Java runtime & client size based on SemVer / Year snapshots
pub fn smart_estimate_meta(id: &str) -> (String, String) {
    let parts: Vec<u32> = id
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();

    let first = parts.first().copied().unwrap_or(1);
    let second = parts.get(1).copied().unwrap_or(0);
    let third = parts.get(2).copied().unwrap_or(0);

    // Modern Minecraft (24w+, 26.x, or >= 1.20.5) mandates Java 21
    let java = if first >= 24 || (first == 1 && (second > 20 || (second == 20 && third >= 5))) {
        "Java 21"
    } else if first >= 21 || (first == 1 && second >= 18) {
        "Java 17"
    } else if first == 20 || (first == 1 && second == 17) {
        "Java 16"
    } else {
        "Java 8"
    };

    let size = if first >= 20 || (first == 1 && second >= 20) {
        "~28.5 MB"
    } else if first == 1 && second >= 16 {
        "~21.0 MB"
    } else {
        "~14.5 MB"
    };

    (size.to_string(), java.to_string())
}

// Fetch official version package to get exact client byte size and Java spec
pub async fn fetch_version_meta(id: String, url: String) -> Result<(String, String, String), String> {
    let resp = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    let pkg = resp.json::<VersionPackage>().await.map_err(|e| e.to_string())?;

    let size_str = if let Some(downloads) = pkg.downloads {
        if let Some(client) = downloads.client {
            format!("{:.1} MB", client.size as f64 / 1_048_576.0)
        } else {
            "~25.0 MB".to_string()
        }
    } else {
        "~25.0 MB".to_string()
    };

    let java_str = if let Some(jv) = pkg.java_version {
        format!("Java {}", jv.major_version)
    } else {
        smart_estimate_meta(&id).1
    };

    Ok((id, size_str, java_str))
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