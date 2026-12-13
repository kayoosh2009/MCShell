use iced::widget::{button, column, container, image, row, text, text_input, horizontal_space};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Theme};
use crate::system::SystemContext;
use crate::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Versions,
    OsInfo,
}

// Outlined button style for monochrome look
pub fn outline_button_style(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let border_color = if is_active || matches!(status, button::Status::Hovered) {
            Color::WHITE
        } else {
            Color::from_rgb(0.4, 0.4, 0.4)
        };

        button::Style {
            background: Some(Color::BLACK.into()),
            text_color: Color::WHITE,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 2.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

// Outlined text input style
pub fn outline_input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => Color::WHITE,
        _ => Color::from_rgb(0.4, 0.4, 0.4),
    };

    text_input::Style {
        background: Color::BLACK.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 2.0.into(),
        },
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.4, 0.4, 0.4),
        value: Color::WHITE,
        selection: Color::from_rgb(0.2, 0.2, 0.2),
    }
}

// Left navigation sidebar
pub fn sidebar<'a>(current_tab: Tab) -> Element<'a, Message> {
    let make_tab_btn = |label: &'static str, tab: Tab, icon_path: &'static str| {
        let is_active = tab == current_tab;
        let content = row![
            image(icon_path).width(16).height(16),
            text(label).size(13),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        button(content)
            .width(Length::Fill)
            .padding([8, 12])
            .style(outline_button_style(is_active))
            .on_press(Message::TabSelected(tab))
    };

    column![
        make_tab_btn("Home", Tab::Home, "assets/icons/home.png"),
        make_tab_btn("Versions", Tab::Versions, "assets/icons/version.png"),
        make_tab_btn("OS Info", Tab::OsInfo, "assets/icons/info.png"),
    ]
    .spacing(10)
    .width(Length::Fixed(150.0))
    .padding(15)
    .into()
}

// Bottom launch & player control bar
pub fn bottom_bar<'a>(
    username: &'a str,
    selected_version: &'a str,
    status: &'a str,
) -> Element<'a, Message> {
    let username_input = text_input("Username", username)
        .on_input(Message::UsernameChanged)
        .style(outline_input_style)
        .padding(8)
        .width(Length::Fixed(180.0));

    let version_badge = container(
        text(format!("Version: {}", selected_version)).size(13)
    )
    .style(|_theme| container::Style {
        border: Border {
            color: Color::from_rgb(0.4, 0.4, 0.4),
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    })
    .padding([8, 12]);

    let launch_btn = button(text("LAUNCH").size(14))
        .style(outline_button_style(false))
        .on_press(Message::LaunchClicked)
        .padding([8, 24]);

    let status_info = text(status).size(12);

    row![
        column![username_input, status_info].spacing(4),
        horizontal_space(),
        version_badge,
        launch_btn,
    ]
    .spacing(15)
    .padding(15)
    .align_y(Alignment::Center)
    .into()
}

use crate::stats::{LauncherStats, VersionInfo};
use iced::widget::scrollable;

// Card container helper with crisp white border
fn card_container<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(16)
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            border: Border {
                color: Color::from_rgb(0.35, 0.35, 0.35),
                width: 1.0,
                radius: 2.0.into(),
            },
            ..Default::default()
        })
        .into()
}

// Active tab views
pub fn view_home<'a>(info: &'a VersionInfo, stats: &'a LauncherStats) -> Element<'a, Message> {
    // 1. Updates card
    let mut notes_column = column![
        text(format!("Update {} - {}", info.version, info.title)).size(15),
    ]
    .spacing(6);

    for note in &info.notes {
        notes_column = notes_column.push(text(format!("• {}", note)).size(12));
    }
    let updates_card = card_container(notes_column);

    // 2. Launcher statistics card
    let stat_row = |label: &'static str, val: String| {
        row![
            text(label).size(12).width(Length::Fixed(160.0)),
            text(val).size(12),
        ]
        .spacing(8)
    };

    let stats_card = card_container(
        column![
            text("Launcher Statistics").size(15),
            stat_row("Launcher Version:", stats.version.clone()),
            stat_row("Total Launches:", stats.launch_count.to_string()),
            stat_row("Favorite Version:", stats.favorite_version.clone()),
            stat_row("Playtime:", format!("{:.1} hrs", stats.playtime_hours)),
            stat_row("Binary Size:", format!("{} KB", stats.binary_size_kb)),
            stat_row("Database Size:", format!("{} KB", stats.db_size_kb)),
        ]
        .spacing(6),
    );

    // 3. Binary hash integrity card
    let hash_card = card_container(
        column![
            text("Integrity & Security").size(15),
            text(format!("Binary SHA-256:\n{}", stats.binary_hash)).size(11),
        ]
        .spacing(6),
    );

    scrollable(
        column![updates_card, stats_card, hash_card]
            .spacing(12)
            .padding(20)
            .width(Length::Fill),
    )
    .into()
}

pub fn view_versions<'a>() -> Element<'a, Message> {
    container(
        column![
            text("Versions").size(20),
        ]
        .spacing(8),
    )
    .padding(20)
    .into()
}

pub fn view_os_info<'a>(system: &'a SystemContext) -> Element<'a, Message> {
    let update_button = button(text("Check for Updates").size(13))
        .style(outline_button_style(false))
        .padding([6, 16])
        .on_press(Message::CheckUpdateClicked);

    container(
        column![
            text("OS Info").size(20),
            text(format!("Launcher Version: {}", env!("CARGO_PKG_VERSION"))).size(13),
            text(format!("OS: {}", system.os_name)).size(13),
            text(format!("Directory: {}", system.minecraft_dir.display())).size(13),
            text(format!("Classpath Separator: '{}'", system.classpath_separator())).size(13),
            horizontal_space(),
            update_button,
        ]
        .spacing(12),
    )
    .padding(20)
    .into()
}