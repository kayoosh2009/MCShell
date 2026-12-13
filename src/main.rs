mod system;
mod ui;

use iced::widget::{column, container, horizontal_rule, row};
use iced::{Element, Length, Task, Theme};
use system::SystemContext;
use ui::Tab;

pub fn main() -> iced::Result {
    iced::application("MCShell Launcher", MCShell::update, MCShell::view)
        .theme(MCShell::theme)
        .run()
}

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    UsernameChanged(String),
    LaunchClicked,
}

pub struct MCShell {
    system: SystemContext,
    current_tab: Tab,
    username: String,
    selected_version: String,
    status_text: String,
}

impl Default for MCShell {
    fn default() -> Self {
        Self {
            system: SystemContext::detect(),
            current_tab: Tab::Play,
            username: "Steve".to_string(),
            selected_version: "1.20.4".to_string(),
            status_text: "Ready to launch! (b ᵔ▽ᵔ)b".to_string(),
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
            Message::LaunchClicked => {
                if self.username.trim().is_empty() {
                    self.status_text = "Error: username cannot be empty! (x_x)".to_string();
                } else {
                    self.status_text = format!("Launching {} on {}...", self.username, self.system.os_name);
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
            Tab::Play => ui::view_play(),
            Tab::Versions => ui::view_versions(),
            Tab::Settings => ui::view_settings(&self.system),
        };

        let body = row![
            ui::sidebar(self.current_tab),
            container(content).width(Length::Fill).height(Length::Fill)
        ]
        .height(Length::Fill);

        let bottom = ui::bottom_bar(
            &self.username,
            &self.selected_version,
            &self.status_text,
        );

        column![
            body,
            horizontal_rule(1),
            bottom
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}