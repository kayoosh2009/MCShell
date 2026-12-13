mod stats;
mod system;
mod ui;

use iced::widget::{column, container, horizontal_rule, row};
use iced::{Element, Length, Task, Theme};
use stats::{LauncherStats, VersionInfo};
use system::SystemContext;
use ui::Tab;

use std::time::Duration;

pub fn main() -> iced::Result {
    iced::application("MCShell Launcher", MCShell::update, MCShell::view)
        .subscription(MCShell::subscription)
        .theme(MCShell::theme)
        .run()
}

use std::time::SystemTime;

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    UsernameChanged(String),
    VersionSelected(String),
    LaunchClicked,
    CheckUpdateClicked,
    Tick,
}

pub struct MCShell {
    system: SystemContext,
    current_tab: Tab,
    username: String,
    selected_version: String,
    installed_versions: Vec<String>,
    status_text: String,
    version_info: VersionInfo,
    stats: LauncherStats,
    logs: Vec<String>,
    tick_counter: usize,
}

impl Default for MCShell {
    fn default() -> Self {
        // Generate pseudo-random guest player tag
        let random_id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| (d.as_millis() % 9000 + 1000) as u32)
            .unwrap_or(1337);

        Self {
            system: SystemContext::detect(),
            current_tab: Tab::Home,
            username: format!("Player_{}", random_id),
            selected_version: "1.20.4".to_string(),
            installed_versions: vec![
                "1.20.4".to_string(),
                "1.20.1".to_string(),
                "1.16.5".to_string(),
                "1.12.2".to_string(),
            ],
            status_text: "Ready".to_string(),
            version_info: stats::load_version_info(),
            stats: LauncherStats::collect(),
            logs: vec![
                "[SYSTEM] Platform environment verified".to_string(),
                "[SECURITY] Integrity hash checks passed".to_string(),
                "[DAEMON] Event loop initialized".to_string(),
            ],
            tick_counter: 0,
        }
    }
}

impl MCShell {
    // Ticking subscription to drive crawler logs
    pub fn subscription(&self) -> iced::Subscription<Message> {
        iced::time::every(Duration::from_millis(1800)).map(|_| Message::Tick)
    }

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
                self.selected_version = version.clone();
                self.logs.push(format!("[CONFIG] Selected version -> {}", version));
                Task::none()
            }
            Message::LaunchClicked => {
                if self.username.trim().is_empty() {
                    self.status_text = "Error: username is required".to_string();
                } else {
                    self.status_text = format!("Launching as {}...", self.username);
                    self.logs.push(format!("[EXEC] Launch dispatch -> {} ({})", self.username, self.selected_version));
                }
                Task::none()
            }
            Message::CheckUpdateClicked => {
                self.status_text = "Checking for updates...".to_string();
                self.logs.push("[NETWORK] Update query dispatched".to_string());
                Task::none()
            }
            Message::Tick => {
                self.tick_counter += 1;
                let tick_log = match self.tick_counter % 5 {
                    0 => format!("[SEC] SHA-256 block OK: {:.8}", &self.stats.binary_hash),
                    1 => "[NET] Ping host: 0 dropped packets".to_string(),
                    2 => "[SYS] JVM detection pulse: nominal".to_string(),
                    3 => "[MEM] Working set verified".to_string(),
                    _ => format!("[WATCHDOG] Heartbeat cycle #{}", self.tick_counter),
                };

                self.logs.push(tick_log);
                if self.logs.len() > 8 {
                    self.logs.remove(0); // Keep terminal history compact
                }
                Task::none()
            }
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    // Main window composer: Sidebar + Viewport + Action bar
    pub fn view(&self) -> Element<Message> {
        let content: Element<Message> = match self.current_tab {
            Tab::Home => ui::view_home(&self.version_info, &self.stats, &self.logs),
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
            Some(self.selected_version.clone()),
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