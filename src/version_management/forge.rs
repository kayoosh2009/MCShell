use std::fs;
use std::process::Command;

use anyhow::{anyhow, bail, Result};
use serde_json::Value;

use crate::paths;
use crate::versions::{download_to, install_version};

pub fn fetch_forge_version(mc_version: &str) -> Result<String> {
    let url = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
    let body: Value = ureq::get(url).call()?.into_json()?;
    let promos = body["promos"].as_object().ok_or_else(|| anyhow!("bad forge promotions"))?;

    let rec = format!("{mc_version}-recommended");
    let lat = format!("{mc_version}-latest");
    promos
        .get(&rec)
        .or_else(|| promos.get(&lat))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow!("no forge version found for {mc_version}"))
}

pub fn install_forge(mc_version: &str, progress: &dyn Fn(String)) -> Result<String> {
    progress(format!("fetching forge version for {mc_version}..."));
    let forge_ver = fetch_forge_version(mc_version)?;
    let full = format!("{mc_version}-{forge_ver}");

    progress(format!("checking parent vanilla version: {mc_version}"));
    install_version(mc_version, progress)?;

    let url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{full}/forge-{full}-installer.jar"
    );
    let tmp_dir = paths::data_dir().join("tmp");
    fs::create_dir_all(&tmp_dir)?;
    let installer = tmp_dir.join(format!("forge-{full}-installer.jar"));

    progress(format!("downloading forge {forge_ver} installer..."));
    download_to(&url, &installer)?;

    progress("running forge installer (this may take a minute)...".to_string());
    let out = Command::new("java")
        .arg("-jar")
        .arg(&installer)
        .arg("--installClient")
        .arg(paths::game_dir())
        .output()?;

    let _ = fs::remove_file(&installer);

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        bail!("forge installer failed: {err}");
    }

    progress(format!("forge {forge_ver} for {mc_version}: install complete"));
    Ok(full)
}