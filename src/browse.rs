use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::{Mutex, OnceLock};

static IMG_CACHE: OnceLock<Mutex<HashMap<String, Vec<u8>>>> = OnceLock::new();

use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};

use crate::{paths, versions};

const API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "MCShell/0.1.0 (github.com/kayoosh2009/MCShell)";

pub fn fetch_image_bytes(url: &str) -> Result<Vec<u8>> {
    if url.is_empty() {
        bail!("empty url");
    }
    let cache = IMG_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(url).cloned() {
        return Ok(hit);
    }
    let resp = ureq::get(url).set("User-Agent", USER_AGENT).call()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(2 * 1024 * 1024).read_to_end(&mut bytes)?;
    let mut map = cache.lock().unwrap();
    if map.len() > 200 {
        map.clear();
    }
    map.insert(url.to_string(), bytes.clone());
    Ok(bytes)
}

pub fn clean_markdown(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .filter(|l| !l.is_empty() && *l != "---" && !l.starts_with("!["))
        .map(|l| l.replace("**", "").replace('`', ""))
        .collect::<Vec<_>>()
        .join("\n")
}

pub struct Context {
    pub mc_version: Option<String>,
    pub loader: Option<String>,
}



fn safe(s: &str) -> Option<String> {
    let ok = !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_');
    ok.then(|| s.to_string())
}

fn kind_of(q: &HashMap<String, String>) -> &'static str {
    if q.get("kind").map(String::as_str) == Some("resourcepack") {
        "resourcepack"
    } else {
        "mod"
    }
}

pub fn detect_context() -> Context {
    let installed = versions::installed_versions();
    let fabric_mc = installed.iter().find_map(|id| {
        let rest = id.strip_prefix("fabric-loader-")?;
        let (_, mc) = rest.split_once('-')?;
        Some(mc.to_string())
    });
    if let Some(mc) = fabric_mc {
        return Context { mc_version: safe(&mc), loader: Some("fabric".to_string()) };
    }
    let vanilla = installed.into_iter().find(|id| !id.starts_with("fabric-loader-"));
    Context { mc_version: vanilla.and_then(|v| safe(&v)), loader: None }
}



fn search(q: &HashMap<String, String>) -> Result<Value> {
    let kind = kind_of(q);
    let ctx = detect_context();

    let mut facets = vec![format!("[\"project_type:{kind}\"]")];
    if let Some(v) = &ctx.mc_version {
        facets.push(format!("[\"versions:{v}\"]"));
    }
    if kind == "mod" {
        if let Some(l) = &ctx.loader {
            facets.push(format!("[\"categories:{l}\"]"));
        }
    }
    let tags: Vec<String> = q.get("tags").map(|s| s.split(',').filter_map(safe).collect()).unwrap_or_default();
    if !tags.is_empty() {
        let group: Vec<String> = tags.iter().map(|t| format!("\"categories:{t}\"")).collect();
        facets.push(format!("[{}]", group.join(",")));
    }
    let facets = format!("[{}]", facets.join(","));

    let query = q.get("q").map(String::as_str).unwrap_or("");
    let offset = q.get("offset").and_then(|o| o.parse::<u32>().ok()).unwrap_or(0).to_string();

    let body: Value = ureq::get(&format!("{API}/search"))
        .set("User-Agent", USER_AGENT)
        .query("query", query)
        .query("facets", &facets)
        .query("limit", "13")
        .query("offset", &offset)
        .call()?
        .into_json()?;
    Ok(body)
}

pub fn list_targets_info() -> Vec<(String, String, String)> {
    versions::installed_versions()
        .into_iter()
        .map(|id| {
            if let Some(rest) = id.strip_prefix("fabric-loader-") {
                if let Some((_, mc)) = rest.split_once('-') {
                    return (mc.to_string(), "fabric".to_string(), format!("{mc} (fabric)"));
                }
            }
            (id.clone(), String::new(), format!("{id} (vanilla)"))
        })
        .collect()
}

pub fn search_api(query: &str, kind: &str, offset: u32) -> Result<Value> {
    let mut map = HashMap::new();
    map.insert("q".to_string(), query.to_string());
    map.insert("kind".to_string(), kind.to_string());
    map.insert("offset".to_string(), offset.to_string());
    search(&map)
}

pub fn fetch_project_info(id: &str) -> Result<Value> {
    fetch_project(id)
}

pub fn install_for_target(id: &str, kind: &str, mc: &str, loader: &str) -> Result<Vec<String>> {
    let ctx = Context {
        mc_version: safe(mc),
        loader: if loader.is_empty() { None } else { safe(loader) },
    };
    install_root(id, kind, &ctx)
}

fn list_targets() -> Vec<Value> {
    versions::installed_versions()
        .into_iter()
        .map(|id| {
            if let Some(rest) = id.strip_prefix("fabric-loader-") {
                if let Some((_, mc)) = rest.split_once('-') {
                    return json!({ "id": id, "mc": mc, "loader": "fabric", "label": format!("{mc} (fabric)") });
                }
            }
            json!({ "id": id, "mc": id, "loader": Value::Null, "label": format!("{id} (vanilla)") })
        })
        .collect()
}

fn fetch_tags(kind: &str) -> Result<Value> {
    let list: Value = ureq::get(&format!("{API}/tag/category")).set("User-Agent", USER_AGENT).call()?.into_json()?;
    let filtered: Vec<Value> = list
        .as_array()
        .ok_or_else(|| anyhow!("bad tag response"))?
        .iter()
        .filter(|c| c["project_type"] == kind)
        .map(|c| json!({ "name": c["name"] }))
        .collect();
    Ok(json!(filtered))
}

fn fetch_project(id: &str) -> Result<Value> {
    if safe(id).is_none() {
        bail!("bad project id");
    }
    let p: Value = ureq::get(&format!("{API}/project/{id}")).set("User-Agent", USER_AGENT).call()?.into_json()?;
    let gallery: Vec<Value> = p["gallery"]
        .as_array()
        .map(|a| a.iter().map(|g| json!({ "url": g["url"], "title": g["title"] })).collect())
        .unwrap_or_default();
    Ok(json!({ "title": p["title"], "body": p["body"], "gallery": gallery }))
}

fn install_root(id: &str, kind: &str, ctx: &Context) -> Result<Vec<String>> {
    let mut done = Vec::new();
    install(id, kind, ctx, &mut Vec::new(), &mut done, 0)?;
    Ok(done)
}

fn record_installed(kind: &str, id: &str, filename: &str) {
    let _ = std::fs::create_dir_all(paths::data_dir());
    let line = format!("{kind}|{id}|{filename}\n");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths::installed_file())
    {
        let _ = f.write_all(line.as_bytes());
    }
}

fn installed_ids(kind: &str) -> Vec<String> {
    let dir = if kind == "mod" { paths::mods_dir() } else { paths::packs_dir() };
    let text = std::fs::read_to_string(paths::installed_file()).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut p = line.splitn(3, '|');
        let (Some(k), Some(id), Some(file)) = (p.next(), p.next(), p.next()) else { continue };
        if k != kind {
            continue;
        }
        // файл должен реально лежать в папке (включая выключенные моды)
        let exists = dir.join(file).is_file() || dir.join(format!("{file}.disabled")).is_file();
        if exists && !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
    }
    out
}

fn install(id: &str, kind: &str, ctx: &Context, seen: &mut Vec<String>, done: &mut Vec<String>, depth: u8) -> Result<()> {
    if depth > 3 || seen.iter().any(|s| s == id) {
        return Ok(());
    }
    if safe(id).is_none() {
        bail!("bad project id");
    }
    seen.push(id.to_string());

    let mut req = ureq::get(&format!("{API}/project/{id}/version")).set("User-Agent", USER_AGENT);
    if let Some(v) = &ctx.mc_version {
        req = req.query("game_versions", &format!("[\"{v}\"]"));
    }
    if kind == "mod" {
        if let Some(l) = &ctx.loader {
            req = req.query("loaders", &format!("[\"{l}\"]"));
        }
    }
    let list: Value = req.call()?.into_json()?;
    let version = list.as_array().and_then(|a| a.first()).ok_or_else(|| anyhow!("no compatible version found"))?;

    let file = version["files"]
        .as_array()
        .and_then(|f| f.iter().find(|f| f["primary"] == true).or_else(|| f.first()))
        .ok_or_else(|| anyhow!("no files in version"))?;
    let name = file["filename"].as_str().unwrap_or_default();
    let url = file["url"].as_str().unwrap_or_default();

    let bad_name = name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..");
    if bad_name || !url.starts_with("https://cdn.modrinth.com/") {
        bail!("bad file entry");
    }

    let dir = if kind == "mod" { paths::mods_dir() } else { paths::packs_dir() };
    versions::download_to(url, &dir.join(name))?;
    done.push(name.to_string());
    record_installed(kind, id, name);

    if let Some(deps) = version["dependencies"].as_array() {
        for d in deps.iter().filter(|d| d["dependency_type"] == "required") {
            if let Some(pid) = d["project_id"].as_str() {
                install(pid, kind, ctx, seen, done, depth + 1)?;
            }
        }
    }
    Ok(())
}