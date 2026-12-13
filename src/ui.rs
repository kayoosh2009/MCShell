use iced::widget::{button, column, container, horizontal_space, image, pick_list, row, text, text_input};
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

// Outlined pick list dropdown style
pub fn outline_pick_list_style(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let border_color = match status {
        pick_list::Status::Opened | pick_list::Status::Hovered => Color::WHITE,
        _ => Color::from_rgb(0.4, 0.4, 0.4),
    };

    pick_list::Style {
        text_color: Color::WHITE,
        placeholder_color: Color::from_rgb(0.4, 0.4, 0.4),
        handle_color: Color::WHITE,
        background: Color::BLACK.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 2.0.into(),
        },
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
    selected_version: Option<String>,
    installed_versions: &'a [String],
) -> Element<'a, Message> {
    // Nickname input with user icon
    let user_field = row![
        image("assets/icons/name.png").width(18).height(18),
        text_input("Username", username)
            .on_input(Message::UsernameChanged)
            .style(outline_input_style)
            .padding([6, 10])
            .width(Length::Fixed(160.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // Version dropdown with version icon
    let version_field = row![
        image("assets/icons/version.png").width(18).height(18),
        pick_list(
            installed_versions,
            selected_version,
            Message::VersionSelected,
        )
        .style(outline_pick_list_style)
        .padding([6, 12]),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // Far-corner launch button with run icon
    let launch_btn = button(
        row![
            image("assets/icons/run.png").width(16).height(16),
            text("LAUNCH").size(14),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .style(outline_button_style(false))
    .on_press(Message::LaunchClicked)
    .padding([8, 22]);

    row![
        user_field,
        version_field,
        horizontal_space(),
        launch_btn,
    ]
    .spacing(16)
    .padding(14)
    .align_y(Alignment::Center)
    .into()
}

use crate::stats::{LauncherStats, VersionInfo};
use iced::widget::scrollable;

// Card container helper with custom sizing and crisp outline
fn card_container<'a>(
    content: impl Into<Element<'a, Message>>,
    height: Length,
) -> Element<'a, Message> {
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(height)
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

// Active tab views: split layout (Left: Updates full height, Right: Stats + Live monitor)
pub fn view_home<'a>(
    info: &'a VersionInfo,
    stats: &'a LauncherStats,
    logs: &'a [String],
) -> Element<'a, Message> {
    // 1. Updates card (Left column)
    let mut notes_column = column![
        text(format!("Changelog: v{} - {}", info.version, info.title)).size(15),
        horizontal_space(),
    ]
    .spacing(8);

    for note in &info.notes {
        notes_column = notes_column.push(text(format!("• {}", note)).size(12));
    }
    let updates_card = card_container(scrollable(notes_column), Length::Fill);

    // 2. Launcher statistics card (Right top)
    let stat_row = |label: &'static str, val: String| {
        row![
            text(label).size(12).width(Length::Fixed(140.0)),
            text(val).size(12),
        ]
        .spacing(6)
    };

    let stats_card = card_container(
        column![
            text("Statistics").size(15),
            stat_row("Version:", stats.version.clone()),
            stat_row("Launches:", stats.launch_count.to_string()),
            stat_row("Favorite:", stats.favorite_version.clone()),
            stat_row("Playtime:", format!("{:.1} hrs", stats.playtime_hours)),
            stat_row("Binary Size:", format!("{} KB", stats.binary_size_kb)),
            stat_row("Database:", format!("{} KB", stats.db_size_kb)),
        ]
        .spacing(5),
        Length::FillPortion(1),
    );

    // 3. Live monitor / crawling logs card (Right bottom)
    let mut log_items = column![
        text("Integrity Monitor & Stream").size(14),
        text(format!("SHA-256: {}...", &stats.binary_hash[..stats.binary_hash.len().min(16)])).size(11),
    ]
    .spacing(4);

    for entry in logs {
        log_items = log_items.push(text(entry).size(11));
    }

    let logs_card = card_container(scrollable(log_items), Length::FillPortion(1));

    // Right side column containing top stats and bottom logs
    let right_column = column![stats_card, logs_card]
        .spacing(12)
        .width(Length::FillPortion(1))
        .height(Length::Fill);

    // Main 2-column home view
    row![
        container(updates_card).width(Length::FillPortion(1)).height(Length::Fill),
        right_column,
    ]
    .spacing(12)
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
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