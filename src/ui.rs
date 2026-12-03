use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use anyhow::Result;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};

use crate::app::{App, Tab};
use crate::{paths, window};

slint::include_modules!();

fn kv_item(label: &str, value: String) -> KeyValueItem {
    KeyValueItem {
        label: SharedString::from(label),
        value: SharedString::from(value),
    }
}

fn load_skin_3d(yaw: f32, pitch: f32) -> slint::Image {
    if let Ok(img) = image::open(paths::skin_file()) {
        return crate::skin_view::render_3d(&img, yaw, pitch);
    }
    slint::Image::default()
}

fn load_bg_image() -> slint::Image {
    let bytes = include_bytes!("../ui/icons/backgroud.png");
    match image::load_from_memory(bytes) {
        Ok(img) => {
            let small = img.thumbnail(960, 620).to_rgba8();
            let blurred = image::imageops::blur(&small, 3.0);
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                blurred.as_raw(),
                blurred.width(),
                blurred.height(),
            );
            slint::Image::from_rgba8(buf)
        }
        Err(e) => {
            eprintln!("bg image decode error: {e}");
            slint::Image::default()
        }
    }
}

fn sync_ui(win: &MainWindow, app: &App) {
    win.set_status(SharedString::from(app.status.as_str()));
    win.set_username(SharedString::from(app.profile.username.as_str()));
    win.set_uuid(SharedString::from(app.profile.offline_uuid()));
    win.set_hide_after_launch(app.hide_after_launch);
    win.set_show_logs_separate(app.show_logs_separate);
    win.set_discord_on(app.discord_on);
    win.set_has_skin(app.has_skin);

    if app.has_skin && win.get_skin_preview().size().width == 0 {
        win.set_skin_preview(load_skin_3d(0.45, 0.15));
    }

    let history: Vec<SkinHistoryItem> = crate::skin::list_history()
        .into_iter()
        .filter_map(|(name, path)| {
            let img = image::open(path).ok()?;
            Some(SkinHistoryItem {
                name: SharedString::from(name),
                preview: crate::skin_view::render_preview(&img),
            })
        })
        .collect();
    win.set_skin_history(ModelRc::from(Rc::new(VecModel::from(history))));

    let progress: Vec<SharedString> = app.progress_log.iter().map(SharedString::from).collect();
    win.set_progress_log(ModelRc::from(Rc::new(VecModel::from(progress))));

    let installed: Vec<SharedString> = app.installed.iter().map(SharedString::from).collect();
    win.set_installed_versions(ModelRc::from(Rc::new(VecModel::from(installed))));
    if win.get_selected_version().is_empty() {
        if let Some(first) = app.installed.first() {
            win.set_selected_version(SharedString::from(first.as_str()));
        }
    }

    let query = win.get_version_search().trim().to_lowercase();
    let remote: Vec<VersionItem> = app
        .remote_versions
        .iter()
        .filter(|v| query.is_empty() || v.id.to_lowercase().contains(&query))
        .map(|v| VersionItem {
            id: SharedString::from(v.id.as_str()),
            kind: SharedString::from(v.kind.as_str()),
        })
        .collect();
    win.set_remote_versions(ModelRc::from(Rc::new(VecModel::from(remote))));

    let files_q = win.get_files_search().trim().to_lowercase();
    let mods_list: Vec<ModItem> = app
        .mods
        .iter()
        .enumerate()
        .filter(|(_, m)| files_q.is_empty() || m.name.to_lowercase().contains(&files_q))
        .map(|(i, m)| ModItem {
            name: SharedString::from(m.name.as_str()),
            enabled: m.enabled,
            index: i as i32,
        })
        .collect();
    win.set_mods(ModelRc::from(Rc::new(VecModel::from(mods_list))));

    let packs: Vec<PackItem> = app
        .packs
        .iter()
        .enumerate()
        .filter(|(_, p)| files_q.is_empty() || p.to_lowercase().contains(&files_q))
        .map(|(i, p)| PackItem {
            name: SharedString::from(p.as_str()),
            index: i as i32,
        })
        .collect();
    win.set_packs(ModelRc::from(Rc::new(VecModel::from(packs))));

    let worlds: Vec<SharedString> = app.worlds.iter().map(SharedString::from).collect();
    win.set_worlds(ModelRc::from(Rc::new(VecModel::from(worlds))));

    let targets: Vec<ExploreTarget> = crate::browse::list_targets_info()
        .into_iter()
        .map(|(mc, loader, label)| ExploreTarget {
            mc: SharedString::from(mc),
            loader: SharedString::from(loader),
            label: SharedString::from(label),
        })
        .collect();
    win.set_explore_targets(ModelRc::from(Rc::new(VecModel::from(targets))));

    let javas: Vec<JavaItem> = crate::java::JAVAS
        .iter()
        .map(|(m, note)| JavaItem {
            major: *m as i32,
            installed: crate::java::is_installed(*m),
            note: SharedString::from(*note),
        })
        .collect();
    win.set_java_list(ModelRc::from(Rc::new(VecModel::from(javas))));

    use crate::stats::{fmt_ago, fmt_bytes, fmt_duration};
    let s = crate::stats::snapshot();
    let biggest = match &s.biggest_world {
        Some((n, b)) => format!("{n} ({})", fmt_bytes(*b)),
        None => "-".to_string(),
    };
    win.set_playing_stats(ModelRc::from(Rc::new(VecModel::from(vec![
        kv_item("Playtime", fmt_duration(s.total_secs)),
        kv_item("Launches", s.launches.to_string()),
        kv_item("Last played", fmt_ago(s.last_played)),
    ]))));
    win.set_storage_stats(ModelRc::from(Rc::new(VecModel::from(vec![
        kv_item("Worlds", format!("{} ({})", s.worlds, fmt_bytes(s.worlds_bytes))),
        kv_item("Biggest world", biggest),
        kv_item("Mods", format!("{} ({})", s.mods, fmt_bytes(s.mods_bytes))),
        kv_item("Texture packs", format!("{} ({})", s.packs, fmt_bytes(s.packs_bytes))),
        kv_item("Launcher data", fmt_bytes(s.data_bytes)),
    ]))));

    use crate::settings::{DISCORD, EMAIL, GITHUB, TELEGRAM};
    win.set_about_github(SharedString::from(GITHUB));
    win.set_about_email(SharedString::from(EMAIL));
    win.set_about_discord(SharedString::from(DISCORD));
    win.set_about_telegram(SharedString::from(TELEGRAM));

    if let Some(r) = &app.crash {
        win.set_crash_visible(true);
        win.set_crash_version(SharedString::from(r.version.as_str()));
        win.set_crash_code(SharedString::from(r.code.map_or("-".to_string(), |c| c.to_string())));
        let findings: Vec<CrashFinding> = r
            .findings
            .iter()
            .map(|(msg, detail)| CrashFinding {
                msg: SharedString::from(msg.as_str()),
                detail: SharedString::from(detail.as_str()),
            })
            .collect();
        win.set_crash_findings(ModelRc::from(Rc::new(VecModel::from(findings))));
        win.set_crash_tail_name(SharedString::from(r.tail_name.as_str()));
        win.set_crash_tail_text(SharedString::from(r.tail.join("\n")));
    } else {
        win.set_crash_visible(false);
    }
}

pub fn run() -> Result<()> {
    let win = MainWindow::new()?;
    win.set_bg_image(load_bg_image());
    let app = Rc::new(RefCell::new(App::new()));
    sync_ui(&win, &app.borrow());

    let bind = |cb: Box<dyn Fn(&mut App)>| {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        move || {
            let mut a = app.borrow_mut();
            cb(&mut a);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        }
    };

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_tab_changed(move |idx| {
            let mut a = app.borrow_mut();
            if let Some(tab) = Tab::ALL.get(idx as usize).copied() {
                a.current_tab = tab;
                a.on_tab_change();
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_save_username(move |name| {
            let mut a = app.borrow_mut();
            let clean = name.trim().to_string();
            if !clean.is_empty() {
                a.profile.set_username(clean);
                a.status = "username saved".to_string();
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    win.on_fetch_versions(bind(Box::new(|a| a.fetch_remote_versions())));

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_search_versions(move |q| {
            let a = app.borrow();
            if let Some(w) = weak.upgrade() {
                w.set_version_search(q);
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_install_forge(move |id| {
            let mut a = app.borrow_mut();
            let clean = id.trim().to_string();
            let target = if !clean.is_empty() { Some(clean) } else { a.last_vanilla.clone() };
            match target {
                Some(mc) => a.spawn_forge_install(mc),
                None => a.status = "type or install a vanilla version first".to_string(),
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_install_version(move |id| {
            let mut a = app.borrow_mut();
            let clean = id.trim().to_string();
            if !clean.is_empty() {
                a.last_vanilla = Some(clean.clone());
                a.spawn_version_install(clean);
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_install_fabric(move |id| {
            let mut a = app.borrow_mut();
            let clean = id.trim().to_string();
            let target = if !clean.is_empty() { Some(clean) } else { a.last_vanilla.clone() };
            match target {
                Some(mc) => a.spawn_fabric_install(mc),
                None => a.status = "type or install a vanilla version first".to_string(),
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_delete_version(move |id| {
            let mut a = app.borrow_mut();
            a.delete_version(&id);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_launch_version(move |id| {
            let mut a = app.borrow_mut();
            if id.trim().is_empty() {
                a.status = "no version selected".to_string();
            } else {
                a.launch_version(id.to_string());
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_toggle_mod(move |idx| {
            let mut a = app.borrow_mut();
            a.toggle_mod(idx as usize);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_delete_mod(move |idx| {
            let mut a = app.borrow_mut();
            a.delete_mod(idx as usize);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_search_files(move |q| {
            let a = app.borrow();
            if let Some(w) = weak.upgrade() {
                w.set_files_search(q);
                sync_ui(&w, &a);
            }
        });
    }

    let spawn_explore = |weak: slint::Weak<MainWindow>, query: String, kind: i32, offset: u32, append: bool| {
        let kind_str = if kind == 0 { "mod" } else { "resourcepack" };
        if let Some(w) = weak.upgrade() {
            w.set_explore_loading(true);
            w.set_status(SharedString::from(format!("searching {kind_str}s...")));
            if !append {
                w.set_explore_items(ModelRc::from(Rc::new(VecModel::from(Vec::<ExploreItem>::new()))));
                w.set_explore_has_more(true);
            }
        }
        std::thread::spawn(move || {
            let res = crate::browse::search_api(&query, kind_str, offset).map(|val| {
                val["hits"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .map(|h| {
                                let dl = h["downloads"].as_u64().unwrap_or(0);
                                let dl_str = if dl >= 1_000_000 {
                                    format!("{:.1}M", dl as f64 / 1_000_000.0)
                                } else if dl >= 1_000 {
                                    format!("{:.1}K", dl as f64 / 1_000.0)
                                } else {
                                    dl.to_string()
                                };
                                let icon_rgba = h["icon_url"]
                                    .as_str()
                                    .and_then(|u| crate::browse::fetch_image_bytes(u).ok())
                                    .and_then(|b| image::load_from_memory(&b).ok())
                                    .map(|im| {
                                        let rgba = im.thumbnail(64, 64).to_rgba8();
                                        (rgba.width(), rgba.height(), rgba.into_raw())
                                    });
                                (
                                    h["project_id"].as_str().unwrap_or("").to_string(),
                                    h["title"].as_str().unwrap_or("").to_string(),
                                    h["description"].as_str().unwrap_or("").to_string(),
                                    h["author"].as_str().unwrap_or("").to_string(),
                                    dl_str,
                                    icon_rgba,
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            });
            let _ = slint::invoke_from_event_loop(move || {
                let Some(w) = weak.upgrade() else { return };
                w.set_explore_loading(false);
                match res {
                    Ok(rows) => {
                        let new_items: Vec<ExploreItem> = rows
                            .into_iter()
                            .map(|(id, title, description, author, downloads, icon_rgba)| {
                                let icon = icon_rgba
                                    .map(|(iw, ih, raw)| {
                                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&raw, iw, ih);
                                        slint::Image::from_rgba8(buf)
                                    })
                                    .unwrap_or_default();
                                ExploreItem {
                                    id: SharedString::from(id),
                                    title: SharedString::from(title),
                                    description: SharedString::from(description),
                                    author: SharedString::from(author),
                                    downloads: SharedString::from(downloads),
                                    kind: SharedString::from(kind_str),
                                    icon,
                                }
                            })
                            .collect();
                        w.set_explore_has_more(new_items.len() >= 13);
                        if append {
                            use slint::Model;
                            let cur = w.get_explore_items();
                            let mut all: Vec<ExploreItem> = (0..cur.row_count()).filter_map(|i| cur.row_data(i)).collect();
                            all.extend(new_items);
                            w.set_status(SharedString::from(format!("loaded {} results", all.len())));
                            w.set_explore_items(ModelRc::from(Rc::new(VecModel::from(all))));
                        } else {
                            w.set_status(SharedString::from(format!("found {} results", new_items.len())));
                            w.set_explore_items(ModelRc::from(Rc::new(VecModel::from(new_items))));
                        }
                    }
                    Err(e) => w.set_status(SharedString::from(format!("search error: {e}"))),
                }
            });
        });
    };

    {
        let weak = win.as_weak();
        win.on_search_explore(move |q, kind| {
            spawn_explore(weak.clone(), q.to_string(), kind, 0, false);
        });
    }

    {
        let weak = win.as_weak();
        win.on_load_more_explore(move |q, kind, offset| {
            spawn_explore(weak.clone(), q.to_string(), kind, offset as u32, true);
        });
    }

    {
        let weak = win.as_weak();
        win.on_open_explore_detail(move |id, kind| {
            let id_s = id.to_string();
            let kind_s = kind.to_string();
            if let Some(w) = weak.upgrade() {
                w.set_status(SharedString::from("loading mod info..."));
            }
            let weak_cb = weak.clone();
            std::thread::spawn(move || {
                let res = crate::browse::fetch_project_info(&id_s);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(w) = weak_cb.upgrade() else { return };
                    match res {
                        Ok(val) => {
                            let gallery: Vec<slint::Image> = val["gallery"]
                                .as_array()
                                .map(|arr| {
                                    arr.iter()
                                        .take(4)
                                        .filter_map(|g| g["url"].as_str())
                                        .filter_map(|u| crate::browse::fetch_image_bytes(u).ok())
                                        .filter_map(|b| image::load_from_memory(&b).ok())
                                        .map(|im| {
                                            let rgba = im.thumbnail(360, 200).to_rgba8();
                                            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                                                rgba.as_raw(),
                                                rgba.width(),
                                                rgba.height(),
                                            );
                                            slint::Image::from_rgba8(buf)
                                        })
                                        .collect()
                                })
                                .unwrap_or_default();
                            let clean_body = crate::browse::clean_markdown(val["body"].as_str().unwrap_or(""));
                            w.set_explore_detail(ExploreDetail {
                                id: SharedString::from(id_s),
                                title: SharedString::from(val["title"].as_str().unwrap_or("")),
                                author: SharedString::from(""),
                                description: SharedString::from(""),
                                body: SharedString::from(clean_body),
                                kind: SharedString::from(kind_s),
                                gallery: ModelRc::from(Rc::new(VecModel::from(gallery))),
                            });
                            w.set_explore_detail_visible(true);
                            w.set_status(SharedString::from("Ready"));
                        }
                        Err(e) => w.set_status(SharedString::from(format!("info error: {e}"))),
                    }
                });
            });
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_install_explore(move |id, kind, mc, loader| {
            let id_s = id.to_string();
            let kind_s = kind.to_string();
            let mc_s = mc.to_string();
            let loader_s = loader.to_string();
            {
                let mut a = app.borrow_mut();
                a.status = format!("installing {id_s} for {mc_s}...");
                if let Some(w) = weak.upgrade() {
                    sync_ui(&w, &a);
                }
            }
            let weak_cb = weak.clone();
            std::thread::spawn(move || {
                let res = crate::browse::install_for_target(&id_s, &kind_s, &mc_s, &loader_s);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(w) = weak_cb.upgrade() else { return };
                    match res {
                        Ok(files) => {
                            w.set_status(SharedString::from(format!("installed {}", files.join(", "))));
                            let mods_list: Vec<ModItem> = crate::mods::list()
                                .into_iter()
                                .enumerate()
                                .map(|(i, m)| ModItem {
                                    name: SharedString::from(m.name),
                                    enabled: m.enabled,
                                    index: i as i32,
                                })
                                .collect();
                            w.set_mods(ModelRc::from(Rc::new(VecModel::from(mods_list))));
                            let packs_list: Vec<PackItem> = crate::packs::list()
                                .into_iter()
                                .enumerate()
                                .map(|(i, p)| PackItem {
                                    name: SharedString::from(p),
                                    index: i as i32,
                                })
                                .collect();
                            w.set_packs(ModelRc::from(Rc::new(VecModel::from(packs_list))));
                        }
                        Err(e) => w.set_status(SharedString::from(format!("install error: {e}"))),
                    }
                });
            });
        });
    }

    win.on_open_mods_folder(|| window::open_folder(&paths::mods_dir()));

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_delete_pack(move |idx| {
            let mut a = app.borrow_mut();
            a.delete_pack(idx as usize);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    win.on_open_packs_folder(|| window::open_folder(&paths::packs_dir()));

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_export_world(move |idx| {
            let mut a = app.borrow_mut();
            a.export_world(idx as usize);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    win.on_open_worlds_folder(|| window::open_folder(&paths::saves_dir()));

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_toggle_setting(move |i| {
            let mut a = app.borrow_mut();
            a.toggle_setting(i as usize);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_install_java(move |major| {
            let mut a = app.borrow_mut();
            a.spawn_java_install(major as u32);
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_remove_java(move |major| {
            let mut a = app.borrow_mut();
            a.status = match crate::java::remove(major as u32) {
                Ok(()) => format!("java {major} removed"),
                Err(e) => format!("remove error: {e}"),
            };
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    win.on_open_link(|url| window::open_url(&url));
    win.on_close_crash(bind(Box::new(|a| a.crash = None)));
    win.on_open_logs_folder(|| window::open_folder(&paths::game_dir().join("logs")));

    {
        let app = Rc::clone(&app);
        win.on_open_crash_file(move || {
            if let Some(r) = &app.borrow().crash {
                if let Some(p) = &r.crash_file {
                    window::open_url(p);
                }
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_apply_skin_path(move |raw| {
            let mut a = app.borrow_mut();
            let path = paths::clean_path(&raw);
            match crate::skin::set_skin(&path) {
                Ok(_) => {
                    a.has_skin = true;
                    a.status = "skin updated".to_string();
                }
                Err(e) => a.status = format!("skin error: {e}"),
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        win.on_select_history_skin(move |name| {
            let mut a = app.borrow_mut();
            match crate::skin::select_history(&name) {
                Ok(()) => {
                    a.has_skin = true;
                    a.status = format!("skin: {name}");
                }
                Err(e) => a.status = format!("skin error: {e}"),
            }
            if let Some(w) = weak.upgrade() {
                sync_ui(&w, &a);
            }
        });
    }

    {
        let yaw = Rc::new(RefCell::new(0.45f32));
        let pitch = Rc::new(RefCell::new(0.15f32));
        let weak = win.as_weak();
        win.on_rotate_skin(move |dx, dy| {
            let mut y = yaw.borrow_mut();
            let mut p = pitch.borrow_mut();
            *y += dx * 0.015;
            *p = (*p + dy * 0.015).clamp(-1.2, 1.2);
            if let Some(w) = weak.upgrade() {
                w.set_skin_preview(load_skin_3d(*y, *p));
            }
        });
    }

    let timer = Timer::default();
    {
        let app = Rc::clone(&app);
        let weak = win.as_weak();
        timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
            let mut a = app.borrow_mut();
            let mut dirty = a.poll_progress();
            if let Some(r) = crate::logs::take_pending() {
                a.crash = Some(r);
                dirty = true;
            }
            if dirty {
                if let Some(w) = weak.upgrade() {
                    sync_ui(&w, &a);
                }
            }
        });
    }

    win.run()?;
    Ok(())
}