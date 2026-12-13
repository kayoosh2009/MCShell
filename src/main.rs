mod stats;
mod system;
mod ui;

use iced::widget::{column, container, horizontal_rule, row};
use iced::{Element, Length, Task, Theme};
use stats::{LauncherStats, VersionInfo};
use system::SystemContext;
use ui::Tab;

use std::time::SystemTime;

pub fn main() -> iced::Result {
    iced::application("MCShell Launcher", MCShell::update, MCShell::view)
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
}

impl Default for MCShell {
    fn default() -> Self {
        let system = SystemContext::detect();
        let installed_versions = system.scan_installed_versions();
        let selected_version = installed_versions.first().cloned();

        // Generate pseudo-random guest player tag
        let random_id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| (d.as_millis() % 9000 + 1000) as u32)
            .unwrap_or(1337);

        Self {
            username: format!("Player_{}", random_id),
            selected_version,
            installed_versions,
            status_text: "Ready".to_string(),
            version_info: stats::load_version_info(),
            stats: LauncherStats::collect(),
            system,
            current_tab: Tab::Home,
        }
    }
}

impl MCShell {
    // Central event router
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TabSelected(tab) => {
                self.current_tab = tab;
                Task::none()
            }
            Message::UsernameChanged(new_name) => {
                self.username = new_name;
                Task::none()
            }
            Message::VersionSelected(version) => {
                self.selected_version = Some(version);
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
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    // Main window composer: Sidebar + Viewport + Action bar
    pub fn view(&self) -> Element<'_, Message> {
        let content: Element<Message> = match self.current_tab {
            Tab::Home => ui::view_home(&self.version_info, &self.stats),
            Tab::Versions => ui::view_versions(),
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

        container(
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
        .height(Length::Fill)
        .into()
    }
}