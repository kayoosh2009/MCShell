use iced::widget::{button, column, container, row, text, text_input, horizontal_space};
use iced::{Alignment, Element, Length};
use crate::system::SystemContext;
use crate::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Play,
    Versions,
    Settings,
}

// Left navigation sidebar
pub fn sidebar<'a>(current_tab: Tab) -> Element<'a, Message> {
    let make_tab_btn = |label: &'static str, tab: Tab| {
        let btn = button(text(label).size(15))
            .width(Length::Fill)
            .padding(10);

        if tab == current_tab {
            btn // Selected tab style
        } else {
            btn
        }
        .on_press(Message::TabSelected(tab))
    };

    column![
        text("MCShell").size(24),
        horizontal_space(),
        make_tab_btn(" Play", Tab::Play),
        make_tab_btn(" Versions", Tab::Versions),
        make_tab_btn(" Settings", Tab::Settings),
    ]
    .spacing(12)
    .width(Length::Fixed(160.0))
    .padding(15)
    .into()
}

// Bottom launch & player control bar
pub fn bottom_bar<'a>(
    username: &'a str,
    selected_version: &'a str,
    status: &'a str,
) -> Element<'a, Message> {
    let username_input = text_input("Nickname...", username)
        .on_input(Message::UsernameChanged)
        .padding(8)
        .width(Length::Fixed(180.0));

    let version_badge = container(
        text(format!("Version: {}", selected_version)).size(14)
    )
    .padding(8);

    let launch_btn = button(text("PLAY").size(18))
        .on_press(Message::LaunchClicked)
        .padding([10, 28]);

    let status_info = text(status).size(13);

    row![
        column![username_input, status_info].spacing(5),
        horizontal_space(),
        version_badge,
        launch_btn,
    ]
    .spacing(15)
    .padding(15)
    .align_y(Alignment::Center)
    .into()
}

// Active tab views
pub fn view_play<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Welcome to MCShell!").size(26),
            text("Ready to dive into the blocky world? Enter a nickname and hit Play.").size(14),
        ]
        .spacing(10)
        .align_x(Alignment::Center),
    )
    .center(Length::Fill)
    .into()
}

pub fn view_versions<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Version Manager").size(22),
            text("Mojang releases and snapshots will appear here soon.").size(14),
        ]
        .spacing(10),
    )
    .padding(20)
    .into()
}

pub fn view_settings<'a>(system: &'a SystemContext) -> Element<'a, Message> {
    container(
        column![
            text("System Settings").size(22),
            text(format!("Platform: {}", system.os_name)).size(14),
            text(format!("Game Directory: {}", system.minecraft_dir.display())).size(14),
            text(format!("Classpath Separator: '{}'", system.classpath_separator())).size(14),
        ]
        .spacing(12),
    )
    .padding(20)
    .into()
}