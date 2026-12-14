mod config;
mod downloader;
mod stats;
mod system;
mod ui;
mod versions;

use config::AppConfig;
use downloader::DownloadStatus;
use iced::widget::{column, container, horizontal_rule, row, stack};
use iced::{Element, Length, Task, Theme};
use stats::{LauncherStats, VersionInfo};
use system::SystemContext;
use ui::Tab;
use versions::{LoaderType, MojangVersionEntry, VersionManifest};

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

pub fn main() -> iced::Result {
    iced::application("MCShell Launcher", MCShell::update, MCShell::view)
        .subscription(MCShell::subscription)
        .theme(MCShell::theme)
        .run()
}

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    UsernameChanged(String),
    VersionSelected(String),
    LaunchClicked,
    CheckUpdateClicked,
    OpenUrl(String),
    ManifestLoaded(Result<VersionManifest, String>),
    VersionSearchChanged(String),
    ToggleReleasesOnly,
    OpenDownloadSelection(String),
    CancelDownloadSelection,
    InstallVersionRequested(String, LoaderType),
    LoadMoreVersions,
    DownloadTick,
    VersionMetaLoaded(Result<(String, String, String), String>),
    AppInitialized,
}

pub struct MCShell {
    system: SystemContext,
    current_tab: Tab,
    username: String,
    selected_version: Option<String>,
    installed_versions: Vec<String>,
    status_text: String,
    version_info: VersionInfo,
    stats: LauncherStats,
    all_remote_versions: Vec<MojangVersionEntry>,
    search_query: String,
    releases_only: bool,
    display_limit: usize,
    active_download_id: Option<String>,
    download_handle: Option<Arc<Mutex<DownloadStatus>>>,
    download_snapshot: Option<DownloadStatus>,
    version_meta_cache: HashMap<String, (String, String)>,
    is_initializing: bool,
}

impl Default for MCShell {
    fn default() -> Self {
        let system = SystemContext::detect();
        let installed_versions = system.scan_installed_versions();
        let saved_config = AppConfig::load();

        // Restore username or generate new guest tag
        let username = saved_config.as_ref().map(|c| c.username.clone()).unwrap_or_else(|| {
            let random_id = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| (d.as_millis() % 9000 + 1000) as u32)
                .unwrap_or(1337);
            format!("Player_{}", random_id)
        });

        let selected_version = saved_config
            .and_then(|c| c.selected_version)
            .or_else(|| installed_versions.first().cloned());

        Self {
            username,
            selected_version,
            installed_versions,
            status_text: "Ready".to_string(),
            version_info: stats::load_version_info(),
            stats: LauncherStats::collect(),
            system,
            current_tab: Tab::Home,
            all_remote_versions: Vec::new(),
            search_query: String::new(),
            releases_only: true,
            display_limit: 30,
            active_download_id: None,
            download_handle: None,
            download_snapshot: None,
            version_meta_cache: HashMap::new(),
            is_initializing: true,
        }
    }
}

impl MCShell {
    // Poll active download progress or startup initialization timer
    pub fn subscription(&self) -> iced::Subscription<Message> {
        if self.is_initializing {
            iced::time::every(Duration::from_millis(900)).map(|_| Message::AppInitialized)
        } else if self.download_handle.is_some() {
            iced::time::every(Duration::from_millis(150)).map(|_| Message::DownloadTick)
        } else {
            iced::Subscription::none()
        }
    }

    // Central event router
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TabSelected(tab) => {
                self.current_tab = tab;
                if tab == Tab::Versions && self.all_remote_versions.is_empty() {
                    return Task::perform(versions::fetch_version_manifest(), Message::ManifestLoaded);
                }
                Task::none()
            }
            Message::UsernameChanged(new_name) => {
                self.username = new_name;
                AppConfig {
                    username: self.username.clone(),
                    selected_version: self.selected_version.clone(),
                }
                .save();
                Task::none()
            }
            Message::VersionSelected(version) => {
                self.selected_version = Some(version);
                AppConfig {
                    username: self.username.clone(),
                    selected_version: self.selected_version.clone(),
                }
                .save();
                Task::none()
            }
            Message::LaunchClicked => {
                if self.username.trim().is_empty() {
                    self.status_text = "Error: username is required".to_string();
                } else if let Some(ver) = &self.selected_version {
                    self.status_text = format!("Launching as {} ({ver})...", self.username);
                } else {
                    self.status_text = "No version selected".to_string();
                }
                Task::none()
            }
            Message::CheckUpdateClicked => {
                self.status_text = "Checking for updates...".to_string();
                Task::none()
            }
            Message::OpenUrl(url) => {
                let _ = open::that(url);
                Task::none()
            }
            Message::AppInitialized => {
                self.is_initializing = false;
                Task::none()
            }
            Message::ManifestLoaded(Ok(manifest)) => {
                self.all_remote_versions = manifest.versions;

                // Pre-fetch actual size and Java version for the first batch
                let tasks: Vec<Task<Message>> = self
                    .all_remote_versions
                    .iter()
                    .take(self.display_limit)
                    .map(|v| {
                        Task::perform(
                            versions::fetch_version_meta(v.id.clone(), v.url.clone()),
                            Message::VersionMetaLoaded,
                        )
                    })
                    .collect();

                Task::batch(tasks)
            }
            Message::VersionMetaLoaded(Ok((id, size, java))) => {
                self.version_meta_cache.insert(id, (size, java));
                Task::none()
            }
            Message::VersionMetaLoaded(Err(_)) => Task::none(),
            Message::ManifestLoaded(Err(err)) => {
                self.status_text = format!("Manifest error: {err}");
                Task::none()
            }
            Message::VersionSearchChanged(query) => {
                self.search_query = query;
                self.display_limit = 30;
                Task::none()
            }
            Message::ToggleReleasesOnly => {
                self.releases_only = !self.releases_only;
                self.display_limit = 30;
                Task::none()
            }
            Message::OpenDownloadSelection(id) => {
                self.active_download_id = Some(id);
                Task::none()
            }
            Message::CancelDownloadSelection => {
                self.active_download_id = None;
                Task::none()
            }
            Message::InstallVersionRequested(id, loader) => {
                self.active_download_id = None;

                // Find version manifest package URL
                if let Some(ver_entry) = self.all_remote_versions.iter().find(|v| v.id == id) {
                    let handle = downloader::start_real_download(
                        id,
                        loader,
                        ver_entry.url.clone(),
                        self.system.minecraft_dir.clone(),
                    );
                    self.download_handle = Some(handle);
                }
                Task::none()
            }
            Message::DownloadTick => {
                if let Some(ref handle) = self.download_handle {
                    let snapshot = {
                        let status = handle.lock().unwrap();
                        (*status).clone()
                    };

                    if snapshot.is_finished {
                        let installed_name = match snapshot.loader {
                            LoaderType::Vanilla => snapshot.version_id.clone(),
                            _ => format!("{}-{}", snapshot.version_id, snapshot.loader),
                        };

                        self.installed_versions = self.system.scan_installed_versions();
                        self.selected_version = Some(installed_name);
                        self.status_text = "Installation completed".to_string();

                        self.download_handle = None;
                        self.download_snapshot = None;
                    } else if let Some(err) = snapshot.error.clone() {
                        self.status_text = format!("Download error: {err}");
                        self.download_handle = None;
                        self.download_snapshot = None;
                    } else {
                        self.download_snapshot = Some(snapshot);
                    }
                }
                Task::none()
            }
            Message::LoadMoreVersions => {
                let start = self.display_limit;
                self.display_limit += 30;

                let tasks: Vec<Task<Message>> = self
                    .all_remote_versions
                    .iter()
                    .skip(start)
                    .take(30)
                    .map(|v| {
                        Task::perform(
                            versions::fetch_version_meta(v.id.clone(), v.url.clone()),
                            Message::VersionMetaLoaded,
                        )
                    })
                    .collect();

                Task::batch(tasks)
            }
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    // Main window composer: Sidebar + Viewport + Action bar
    pub fn view(&self) -> Element<'_, Message> {
        if self.is_initializing {
            return ui::view_startup_splash();
        }

        let content: Element<Message> = match self.current_tab {
            Tab::Home => ui::view_home(&self.version_info, &self.stats),
            Tab::Versions => ui::view_versions(
                &self.all_remote_versions,
                &self.search_query,
                self.releases_only,
                self.display_limit,
                self.active_download_id.as_deref(),
                &self.version_meta_cache,
            ),
            Tab::OsInfo => ui::view_os_info(&self.system),
        };

        let body = row![
            ui::sidebar(self.current_tab),
            container(content).width(Length::Fill).height(Length::Fill)
        ]
        .height(Length::Fill);

        let bottom = ui::bottom_bar(
            &self.username,
            self.selected_version.clone(),
            &self.installed_versions,
        );

        let main_view = container(
            column![
                body,
                horizontal_rule(1),
                bottom
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .style(|_theme| container::Style {
            background: Some(iced::Color::BLACK.into()),
            text_color: Some(iced::Color::WHITE),
            ..Default::default()
        })
        .width(Length::Fill)
        .height(Length::Fill);

        // Non-blocking top-right overlay widget allowing full UI interaction during download
        if let Some(ref dl) = self.download_snapshot {
            let widget = container(ui::view_top_right_download_widget(dl))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Top)
                .padding([16, 20]);

            stack![main_view, widget].into()
        } else {
            main_view.into()
        }
    }
}