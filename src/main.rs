#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod launcher;
mod paths;
mod profile;
mod skin;
mod ui;
mod version_management;
mod skin_view;
mod skin_server;
mod window;
mod browse;
mod mods;
mod packs;
mod worlds;
mod discord;
mod stats;
mod logs;
mod settings;

pub use version_management::{fabric, forge, java, versions};

use anyhow::Result;

fn main() -> Result<()> {
    if settings::load().discord {
        discord::init();
    }
    stats::init();
    let result = ui::run();
    discord::shutdown();
    result
}