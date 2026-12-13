mod system;

use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length, Task, Theme};
use system::SystemContext;

pub fn main() -> iced::Result {
    iced::application("MCShell Launcher", MCShell::update, MCShell::view)
        .theme(MCShell::theme)
        .run()
}

#[derive(Debug, Clone)]
pub enum Page {
    Home,
    Settings,
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    LaunchClicked,
}

pub struct MCShell {
    system: SystemContext,
    current_page: Page,
    status_text: String,
}

impl Default for MCShell {
    fn default() -> Self {
        Self {
            system: SystemContext::detect(),
            current_page: Page::Home,
            status_text: "Готов к запуску (ﾉ◕ヮ◕)ﾉ*:･ﾟ✧".to_string(),
        }
    }
}

impl MCShell {
    // Центральный диспетчер логики
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Navigate(page) => {
                self.current_page = page;
                Task::none()
            }
            Message::LaunchClicked => {
                self.status_text = format!("Запуск на {}...", self.system.os_name);
                Task::none()
            }
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    // Центральный рендерер UI
    pub fn view(&self) -> Element<Message> {
        let nav_bar = row![
            button("Главная").on_press(Message::Navigate(Page::Home)),
            button("Настройки").on_press(Message::Navigate(Page::Settings)),
        ]
        .spacing(10);

        let content: Element<Message> = match self.current_page {
            Page::Home => self.view_home(),
            Page::Settings => self.view_settings(),
        };

        container(
            column![nav_bar, content]
                .spacing(20)
                .padding(20)
                .width(Length::Fill)
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn view_home(&self) -> Element<Message> {
        column![
            text("MCShell").size(32),
            text(format!("Система: {}", self.system.os_name)).size(16),
            text(format!("Статус: {}", self.status_text)).size(14),
            button("Играть").on_press(Message::LaunchClicked).padding(12),
        ]
        .spacing(15)
        .align_x(Alignment::Center)
        .into()
    }

    fn view_settings(&self) -> Element<Message> {
        column![
            text("Настройки лаунчера").size(24),
            text(format!(
                "Путь к .minecraft: {}",
                self.system.minecraft_dir.display()
            )),
            text(format!(
                "Разделитель Classpath: '{}'",
                self.system.classpath_separator()
            )),
        ]
        .spacing(15)
        .align_x(Alignment::Start)
        .into()
    }
}