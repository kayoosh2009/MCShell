use std::fs;

use anyhow::Result;

use crate::paths;

pub fn list() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(paths::packs_dir()) {
        for e in entries.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            let is_zip = p.is_file() && name.ends_with(".zip");
            let is_dir = p.is_dir() && p.join("pack.mcmeta").is_file();
            if is_zip || is_dir {
                out.push(name);
            }
        }
    }
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    out
}

pub fn remove(name: &str) -> Result<()> {
    let p = paths::packs_dir().join(name);
    if p.is_dir() {
        fs::remove_dir_all(p)?;
    } else {
        fs::remove_file(p)?;
    }
    Ok(())
}