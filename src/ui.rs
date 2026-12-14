use iced::widget::{
    button, column, container, horizontal_space, image, pick_list, progress_bar, row,
    scrollable, text, text_input, vertical_space,
};
use iced::{Alignment, Border, Color, Element, Length, Shadow, Theme};
use crate::downloader::DownloadStatus;
use crate::system::SystemContext;
use crate::versions::{smart_estimate_meta, LoaderType, MojangVersionEntry};
use crate::Message;
use std::collections::HashMap;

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

// Framed input container helper that hosts leading icons inside
fn input_frame<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding([4, 10])
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            border: Border {
                color: Color::from_rgb(0.4, 0.4, 0.4),
                width: 1.0,
                radius: 2.0.into(),
            },
            ..Default::default()
        })
        .into()
}

// Seamless transparent text input style for use inside input_frame
pub fn transparent_input_style(_theme: &Theme, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
        icon: Color::WHITE,
        placeholder: Color::from_rgb(0.4, 0.4, 0.4),
        value: Color::WHITE,
        selection: Color::from_rgb(0.2, 0.2, 0.2),
    }
}

// Seamless transparent pick list style for use inside input_frame
pub fn transparent_pick_list_style(_theme: &Theme, _status: pick_list::Status) -> pick_list::Style {
    pick_list::Style {
        text_color: Color::WHITE,
        placeholder_color: Color::from_rgb(0.4, 0.4, 0.4),
        handle_color: Color::WHITE,
        background: Color::TRANSPARENT.into(),
        border: Border::default(),
    }
}

// Colored outlined button style for specific mod loaders
pub fn loader_button_style(loader: LoaderType) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let base_color = match loader {
            LoaderType::Vanilla => Color::WHITE,
            LoaderType::Fabric => Color::from_rgb(0.28, 0.86, 0.42),
            LoaderType::Forge => Color::from_rgb(0.85, 0.52, 0.28),
        };

        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => {
                Color::from_rgba(base_color.r, base_color.g, base_color.b, 0.15)
            }
            _ => Color::BLACK,
        };

        button::Style {
            background: Some(bg.into()),
            text_color: base_color,
            border: Border {
                color: base_color,
                width: 1.0,
                radius: 2.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

// Subtle, minimalist semi-transparent white scrollbar style
pub fn minimal_scrollbar_style(_theme: &Theme, _status: scrollable::Status) -> scrollable::Style {
    let rail = scrollable::Rail {
        background: Some(Color::TRANSPARENT.into()),
        border: Border::default(),
        scroller: scrollable::Scroller {
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.20),
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
        },
    };

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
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
    // Nickname field with embedded leading icon inside the border
    let user_field = input_frame(
        row![
            image("assets/icons/name.png").width(16).height(16),
            text_input("Username", username)
                .on_input(Message::UsernameChanged)
                .style(transparent_input_style)
                .padding([4, 6])
                .width(Length::Fixed(150.0)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    );

    // Version picker with embedded icon inside the border
    let version_field = input_frame(
        row![
            image("assets/icons/version.png").width(16).height(16),
            pick_list(
                installed_versions,
                selected_version,
                Message::VersionSelected,
            )
            .placeholder("Select version...")
            .style(transparent_pick_list_style)
            .padding([4, 6]),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    );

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
    .padding([8, 24]);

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

// Active tab views: Left full-height Changelog + Right column (Stats fill, compact square socials at bottom)
pub fn view_home<'a>(
    info: &'a VersionInfo,
    stats: &'a LauncherStats,
) -> Element<'a, Message> {
    // 1. Updates card (Left column, full height)
    let mut notes_column = column![
        text(format!("Changelog: v{} - {}", info.version, info.title)).size(15),
        horizontal_space(),
    ]
    .spacing(8);

    for note in &info.notes {
        notes_column = notes_column.push(text(format!("• {}", note)).size(12));
    }
    let updates_card = card_container(scrollable(notes_column), Length::Fill);

    // 2. Statistics card (Takes all remaining vertical space in right column)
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
        .spacing(6),
        Length::Fill,
    );

    // 3. Flush square social tiles aligned to the exact width of the statistics card
    let make_social_btn = |icon_path: &'static str, url: &'static str| {
        button(
            container(image(icon_path).width(30).height(30))
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(85.0))
        .style(outline_button_style(false))
        .on_press(Message::OpenUrl(url.to_string()))
    };

    let links_row = row![
        make_social_btn("assets/icons/linkedin.png", "https://www.linkedin.com/in/kai-klimenko/"),
        make_social_btn("assets/icons/discord.png", "https://discord.gg/huq6EsxEH6"),
        make_social_btn("assets/icons/telegram.png", "https://t.me/kayoosh_channel"),
        make_social_btn("assets/icons/github.png", "https://github.com/kayoosh2009/MCShell"),
    ]
    .spacing(6)
    .width(Length::Fill);

    // Right column: Stats expand on top, 4 flush square tiles at the bottom
    let right_column = column![
        stats_card,
        links_row,
    ]
    .spacing(12)
    .width(Length::FillPortion(1))
    .height(Length::Fill);

    // Master 2-column layout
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

// Versions tab: Search bar, release filter, infinite list with specs and colored buttons
pub fn view_versions<'a>(
    all_versions: &'a [MojangVersionEntry],
    search_query: &'a str,
    releases_only: bool,
    display_limit: usize,
    active_download_id: Option<&'a str>,
    meta_cache: &'a HashMap<String, (String, String)>,
) -> Element<'a, Message> {
    // Search input
    let search_bar = input_frame(
        text_input("Search versions...", search_query)
            .on_input(Message::VersionSearchChanged)
            .style(transparent_input_style)
            .padding([4, 6])
            .width(Length::Fixed(240.0)),
    );

    // Releases only filter button
    let filter_btn = button(
        text(if releases_only { "Type: Releases Only" } else { "Type: All Versions" }).size(12),
    )
    .style(outline_button_style(releases_only))
    .padding([6, 12])
    .on_press(Message::ToggleReleasesOnly);

    let controls = row![search_bar, filter_btn]
        .spacing(12)
        .align_y(Alignment::Center);

    // Filter versions lazily without temporary vector allocations
    let filtered_iter = all_versions.iter().filter(|v| {
        let matches_type = !releases_only || v.version_type == "release";
        let matches_search = search_query.is_empty()
            || v.id.to_lowercase().contains(&search_query.to_lowercase());
        matches_type && matches_search
    });

    let mut version_list = column![].spacing(8).width(Length::Fill);
    let mut displayed_count = 0;
    let mut has_more = false;

    for ver in filtered_iter {
        if displayed_count >= display_limit {
            has_more = true;
            break;
        }
        displayed_count += 1;
        let is_selecting = active_download_id == Some(&ver.id);
        let (size_text, java_text) = meta_cache
            .get(&ver.id)
            .cloned()
            .unwrap_or_else(|| smart_estimate_meta(&ver.id));

        let info_part = row![
            text(&ver.id).size(14).width(Length::Fixed(120.0)),
            container(text(&ver.version_type).size(11))
                .padding([2, 6])
                .style(|_theme| container::Style {
                    border: Border {
                        color: Color::from_rgb(0.3, 0.3, 0.3),
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                }),
            text(size_text).size(11).style(|_theme| text::Style {
                color: Some(Color::from_rgb(0.6, 0.6, 0.6)),
            }),
            text(java_text).size(11).style(|_theme| text::Style {
                color: Some(Color::from_rgb(0.7, 0.7, 0.7)),
            }),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let action_part: Element<'a, Message> = if is_selecting {
            let mut loader_buttons = row![].spacing(6).align_y(Alignment::Center);
            for loader in LoaderType::ALL {
                let btn = button(text(loader.to_string()).size(11))
                    .style(loader_button_style(loader))
                    .padding([4, 10])
                    .on_press(Message::InstallVersionRequested(ver.id.clone(), loader));
                loader_buttons = loader_buttons.push(btn);
            }

            let cancel_btn = button(image("assets/icons/exit.png").width(14).height(14))
                .style(outline_button_style(false))
                .padding([5, 8])
                .on_press(Message::CancelDownloadSelection);

            loader_buttons.push(cancel_btn).into()
        } else {
            button(image("assets/icons/download.png").width(16).height(16))
                .style(outline_button_style(false))
                .padding([6, 10])
                .on_press(Message::OpenDownloadSelection(ver.id.clone()))
                .into()
        };

        let row_item = container(
            row![info_part, horizontal_space(), action_part]
                .align_y(Alignment::Center)
                .width(Length::Fill),
        )
        .padding([8, 14])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            border: Border {
                color: Color::from_rgb(0.25, 0.25, 0.25),
                width: 1.0,
                radius: 2.0.into(),
            },
            ..Default::default()
        });

        version_list = version_list.push(row_item);
    }

    if has_more {
        let load_more_btn = button(text("Load more versions...").size(12))
            .style(outline_button_style(false))
            .padding([8, 20])
            .on_press(Message::LoadMoreVersions);

        version_list = version_list.push(
            container(load_more_btn)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(10),
        );
    }

    column![
        controls,
        scrollable(version_list)
            .style(minimal_scrollbar_style)
            .height(Length::Fill),
    ]
    .spacing(14)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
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

// Compact non-blocking widget displayed at the top-right corner
pub fn view_top_right_download_widget<'a>(dl: &'a DownloadStatus) -> Element<'a, Message> {
    let progress_pct = if dl.total_bytes > 0 {
        (dl.downloaded_bytes as f32 / dl.total_bytes as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let header = row![
        text(format!("Minecraft {}", dl.version_id)).size(13),
        container(text(dl.loader.to_string()).size(10))
            .padding([2, 6])
            .style(|_theme| container::Style {
                border: Border {
                    color: Color::WHITE,
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        horizontal_space(),
        text(format!("{:.0}%", progress_pct * 100.0)).size(12),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let bar = progress_bar(0.0..=1.0, progress_pct)
        .height(Length::Fixed(4.0))
        .style(|_theme| progress_bar::Style {
            background: Color::from_rgb(0.2, 0.2, 0.2).into(),
            bar: Color::WHITE.into(),
            border: Border::default(),
        });

    let downloaded_mb = dl.downloaded_bytes as f64 / 1_048_576.0;
    let total_mb = dl.total_bytes as f64 / 1_048_576.0;

    let details = row![
        text(format!("{}/{} files", dl.completed_files, dl.total_files)).size(11).style(|_theme| text::Style {
            color: Some(Color::from_rgb(0.6, 0.6, 0.6)),
        }),
        horizontal_space(),
        text(format!("{:.1} MB/s", dl.speed_mb_s)).size(11),
    ]
    .width(Length::Fill);

    let current_file_text = text(format!("> {}", dl.current_file))
        .size(10)
        .style(|_theme| text::Style {
            color: Some(Color::from_rgb(0.7, 0.7, 0.7)),
        });

    let mb_row = text(format!("{:.1} / {:.1} MB", downloaded_mb, total_mb))
        .size(10)
        .style(|_theme| text::Style {
            color: Some(Color::from_rgb(0.5, 0.5, 0.5)),
        });

    container(
        column![
            header,
            current_file_text,
            bar,
            details,
            mb_row,
        ]
        .spacing(6)
        .width(Length::Fixed(280.0)),
    )
    .padding([10, 14])
    .style(|_theme| container::Style {
        background: Some(Color::BLACK.into()),
        text_color: Some(Color::WHITE),
        border: Border {
            color: Color::WHITE,
            width: 1.0,
            radius: 3.0.into(),
        },
        shadow: Shadow::default(),
        ..Default::default()
    })
    .into()
}

// Startup loading splash card displayed immediately upon application launch
pub fn view_startup_splash<'a>() -> Element<'a, Message> {
    let content = column![
        image("assets/logonobackgroud.png").width(68).height(68),
        text("MCShell").size(20),
        text("Launcher is starting, please wait...").size(12).style(|_theme| text::Style {
            color: Some(Color::from_rgb(0.65, 0.65, 0.65)),
        }),
    ]
    .spacing(12)
    .align_x(Alignment::Center);

    let splash_box = container(content)
        .padding(28)
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            text_color: Some(Color::WHITE),
            border: Border {
                color: Color::WHITE,
                width: 1.0,
                radius: 4.0.into(),
            },
            shadow: Shadow::default(),
            ..Default::default()
        });

    container(splash_box)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Color::BLACK.into()),
            ..Default::default()
        })
        .into()
}