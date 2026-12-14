use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use serde::Deserialize;
use crate::versions::LoaderType;

#[derive(Debug, Clone)]
pub struct DownloadStatus {
    pub version_id: String,
    pub loader: LoaderType,
    pub current_file: String,
    pub completed_files: usize,
    pub total_files: usize,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_mb_s: f32,
    pub is_finished: bool,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct VersionPackageJson {
    downloads: PackageDownloads,
    libraries: Vec<LibraryEntry>,
}

#[derive(Debug, Deserialize)]
struct PackageDownloads {
    client: DownloadArtifact,
}

#[derive(Debug, Deserialize)]
struct DownloadArtifact {
    path: Option<String>,
    url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct LibraryEntry {
    downloads: Option<LibraryDownloads>,
    rules: Option<Vec<Rule>>,
}

#[derive(Debug, Deserialize)]
struct LibraryDownloads {
    artifact: Option<DownloadArtifact>,
}

#[derive(Debug, Deserialize)]
struct Rule {
    action: String,
    os: Option<OsRule>,
}

#[derive(Debug, Deserialize)]
struct OsRule {
    name: String,
}

fn is_library_allowed(rules: &Option<Vec<Rule>>) -> bool {
    let current_os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    };

    if let Some(rule_list) = rules {
        let mut allowed = false;
        for rule in rule_list {
            let matches_os = rule.os.as_ref().map(|os| os.name == current_os).unwrap_or(true);
            if matches_os {
                allowed = rule.action == "allow";
            }
        }
        allowed
    } else {
        true
    }
}

// Spawns real background downloader for version JSON, client JAR, and all required libraries
pub fn start_real_download(
    version_id: String,
    loader: LoaderType,
    manifest_url: String,
    minecraft_dir: PathBuf,
) -> Arc<Mutex<DownloadStatus>> {
    let status = Arc::new(Mutex::new(DownloadStatus {
        version_id: version_id.clone(),
        loader,
        current_file: "Fetching version metadata...".to_string(),
        completed_files: 0,
        total_files: 1,
        downloaded_bytes: 0,
        total_bytes: 0,
        speed_mb_s: 0.0,
        is_finished: false,
        error: None,
    }));

    let status_clone = Arc::clone(&status);

    tokio::spawn(async move {
        let client = reqwest::Client::new();

        // 1. Fetch version JSON
        let version_json_resp = match client.get(&manifest_url).send().await {
            Ok(resp) => resp,
            Err(e) => {
                let mut s = status_clone.lock().unwrap();
                s.error = Some(format!("Failed to query package: {e}"));
                return;
            }
        };

        let raw_json_bytes = match version_json_resp.bytes().await {
            Ok(b) => b,
            Err(e) => {
                let mut s = status_clone.lock().unwrap();
                s.error = Some(format!("Failed to read package: {e}"));
                return;
            }
        };

        let pkg: VersionPackageJson = match serde_json::from_slice(&raw_json_bytes) {
            Ok(p) => p,
            Err(e) => {
                let mut s = status_clone.lock().unwrap();
                s.error = Some(format!("Package parse error: {e}"));
                return;
            }
        };

        // Determine destination paths
        let folder_name = match loader {
            LoaderType::Vanilla => version_id.clone(),
            _ => format!("{}-{}", version_id, loader),
        };

        let version_dir = minecraft_dir.join("versions").join(&folder_name);
        let libraries_dir = minecraft_dir.join("libraries");

        if let Err(e) = fs::create_dir_all(&version_dir) {
            let mut s = status_clone.lock().unwrap();
            s.error = Some(format!("Cannot create version directory: {e}"));
            return;
        }

        // Save version JSON
        let target_json_path = version_dir.join(format!("{}.json", folder_name));
        let _ = fs::write(target_json_path, &raw_json_bytes);

        // Collect download items (client JAR + allowed libraries)
        let mut download_queue: Vec<(String, PathBuf, u64)> = Vec::new();

        // Client JAR
        let client_dest = version_dir.join(format!("{}.jar", folder_name));
        download_queue.push((pkg.downloads.client.url.clone(), client_dest, pkg.downloads.client.size));

        // Libraries
        for lib in pkg.libraries {
            if is_library_allowed(&lib.rules) {
                if let Some(downloads) = lib.downloads {
                    if let Some(artifact) = downloads.artifact {
                        if let Some(rel_path) = artifact.path {
                            let dest = libraries_dir.join(&rel_path);
                            download_queue.push((artifact.url, dest, artifact.size));
                        }
                    }
                }
            }
        }

        let total_files = download_queue.len();
        let total_bytes: u64 = download_queue.iter().map(|(_, _, s)| *s).sum();

        {
            let mut s = status_clone.lock().unwrap();
            s.total_files = total_files;
            s.total_bytes = total_bytes;
        }

        // 2. Download files with progress and speed tracking
        let start_time = Instant::now();
        let mut downloaded_bytes: u64 = 0;

        for (idx, (url, dest_path, file_size)) in download_queue.into_iter().enumerate() {
            let filename = dest_path
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("unknown")
                .to_string();

            {
                let mut s = status_clone.lock().unwrap();
                s.current_file = filename.clone();
                s.completed_files = idx;
            }

            if let Some(parent) = dest_path.parent() {
                let _ = fs::create_dir_all(parent);
            }

            // Stream file download
            if let Ok(mut resp) = client.get(&url).send().await {
                if let Ok(mut file) = File::create(&dest_path) {
                    while let Ok(Some(chunk)) = resp.chunk().await {
                        if file.write_all(&chunk).is_ok() {
                            downloaded_bytes += chunk.len() as u64;

                            let elapsed = start_time.elapsed().as_secs_f32().max(0.1);
                            let speed = (downloaded_bytes as f32 / (1024.0 * 1024.0)) / elapsed;

                            let mut s = status_clone.lock().unwrap();
                            s.downloaded_bytes = downloaded_bytes;
                            s.speed_mb_s = speed;
                        }
                    }
                }
            } else {
                downloaded_bytes += file_size;
            }
        }

        // 3. Mark complete
        let mut s = status_clone.lock().unwrap();
        s.completed_files = total_files;
        s.downloaded_bytes = s.total_bytes;
        s.is_finished = true;
    });

    status
}