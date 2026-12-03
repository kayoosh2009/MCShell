use std::fs::{self, File};
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};
use zip::write::SimpleFileOptions;

use crate::paths;

pub fn list() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(paths::saves_dir()) {
        for e in entries.flatten() {
            let p = e.path();
            if p.join("level.dat").is_file() {
                if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                    out.push(n.to_string());
                }
            }
        }
    }
    out.sort();
    out
}

fn add_dir(
    zip: &mut zip::ZipWriter<File>,
    base: &Path,
    dir: &Path,
    prefix: &str,
    opts: SimpleFileOptions,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let rel = path.strip_prefix(base)?;
        let name = format!("{prefix}/{}", rel.to_string_lossy());
        if path.is_dir() {
            zip.add_directory(format!("{name}/"), opts)?;
            add_dir(zip, base, &path, prefix, opts)?;
        } else {
            zip.start_file(name, opts)?;
            let mut f = File::open(&path)?;
            std::io::copy(&mut f, zip)?;
        }
    }
    Ok(())
}

pub fn export(name: &str) -> Result<PathBuf> {
    let src = paths::saves_dir().join(name);
    if !src.is_dir() {
        bail!("world not found: {name}");
    }
    let dest = paths::home_dir().join(format!("{name}.zip"));
    let mut zip = zip::ZipWriter::new(File::create(&dest)?);
    let opts = SimpleFileOptions::default();
    zip.add_directory(format!("{name}/"), opts)?;
    add_dir(&mut zip, &src, &src, name, opts)?;
    zip.finish()?;
    Ok(dest)
}

