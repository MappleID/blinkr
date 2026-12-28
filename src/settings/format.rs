//! The settings file's `key=value` lines.

use super::{geometry::sane_position, hotkey};
use crate::types::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, FontChoice, ListMode, MAX_FONT_SIZE, MAX_HEIGHT, MAX_WIDTH,
    MIN_FONT_SIZE, MIN_HEIGHT, MIN_WIDTH, Position, Settings, Theme,
};

pub(super) fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    // Some editors start the file with a byte order mark.
    for line in text.trim_start_matches('\u{feff}').lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "font" => settings.font = parse_font(value).unwrap_or_default(),
            "font_size" => {
                settings.font_size =
                    parse_font_size(value).unwrap_or(Settings::default().font_size);
            }
            "theme" => settings.theme = parse_theme(value).unwrap_or_default(),
            "list" => settings.list_mode = parse_list_mode(value).unwrap_or_default(),
            "show_extras" => settings.show_extras = value.parse().unwrap_or_default(),
            "hide_windows_tools" => {
                settings.hide_windows_tools = value.parse().unwrap_or_default();
            }
            "width" => {
                settings.layout.width =
                    parse_clamped(value, MIN_WIDTH, MAX_WIDTH).unwrap_or(DEFAULT_WIDTH);
            }
            "height" => {
                settings.layout.height =
                    parse_clamped(value, MIN_HEIGHT, MAX_HEIGHT).unwrap_or(DEFAULT_HEIGHT);
            }
            "position" => settings.layout.position = parse_position(value),
            "motion_blur" => settings.motion_blur = value.parse().unwrap_or_default(),
            "hotkey" => settings.hotkey = hotkey::parse(value).unwrap_or_default(),
            _ => {}
        }
    }
    settings
}

/// A whole number brought within `min..=max`; `None` if it is not a number.
fn parse_clamped(value: &str, min: u16, max: u16) -> Option<u16> {
    let number = value.parse::<i64>().ok()?;
    u16::try_from(number.clamp(min.into(), max.into())).ok()
}

/// `x,y`; `None`, which centres the window, if unreadable or absurd.
fn parse_position(value: &str) -> Option<Position> {
    let (x, y) = value.split_once(',')?;
    let position = Position {
        x: x.trim().parse().ok()?,
        y: y.trim().parse().ok()?,
    };
    sane_position(position)
}

fn parse_font(value: &str) -> Option<FontChoice> {
    match value {
        "standard" => Some(FontChoice::Standard),
        "monospace" => Some(FontChoice::Monospace),
        "segoe_ui" => Some(FontChoice::SegoeUi),
        "share_tech_mono" => Some(FontChoice::ShareTechMono),
        "vt323" => Some(FontChoice::Vt323),
        "audiowide" => Some(FontChoice::Audiowide),
        "bubblegum_sans" => Some(FontChoice::BubblegumSans),
        _ => None,
    }
}

fn parse_theme(value: &str) -> Option<Theme> {
    match value {
        "matrix" => Some(Theme::Matrix),
        "amber" => Some(Theme::Amber),
        "ice" => Some(Theme::Ice),
        "graphite" => Some(Theme::Graphite),
        "synthwave" => Some(Theme::Synthwave),
        "sunset" => Some(Theme::Sunset),
        "ocean" => Some(Theme::Ocean),
        _ => None,
    }
}

fn parse_list_mode(value: &str) -> Option<ListMode> {
    match value {
        "all" => Some(ListMode::All),
        "recents" => Some(ListMode::Recents),
        _ => None,
    }
}

fn parse_font_size(value: &str) -> Option<u8> {
    let size = value.parse::<i64>().ok()?;
    u8::try_from(size.clamp(MIN_FONT_SIZE.into(), MAX_FONT_SIZE.into())).ok()
}

pub(super) fn serialize(settings: &Settings) -> String {
    let font = match settings.font {
        FontChoice::Standard => "standard",
        FontChoice::Monospace => "monospace",
        FontChoice::SegoeUi => "segoe_ui",
        FontChoice::ShareTechMono => "share_tech_mono",
        FontChoice::Vt323 => "vt323",
        FontChoice::Audiowide => "audiowide",
        FontChoice::BubblegumSans => "bubblegum_sans",
    };
    let theme = match settings.theme {
        Theme::Matrix => "matrix",
        Theme::Amber => "amber",
        Theme::Ice => "ice",
        Theme::Graphite => "graphite",
        Theme::Synthwave => "synthwave",
        Theme::Sunset => "sunset",
        Theme::Ocean => "ocean",
    };
    let list = match settings.list_mode {
        ListMode::All => "all",
        ListMode::Recents => "recents",
    };
    let mut text = format!(
        "font={font}\nfont_size={}\ntheme={theme}\nlist={list}\nshow_extras={}\n\
         hide_windows_tools={}\n",
        settings.font_size, settings.show_extras, settings.hide_windows_tools
    );
    let layout = settings.layout;
    text.push_str(&format!(
        "width={}\nheight={}\nmotion_blur={}\n",
        layout.width, layout.height, settings.motion_blur
    ));
    if let Some(Position { x, y }) = layout.position {
        text.push_str(&format!("position={x},{y}\n"));
    }
    let shortcut = hotkey::serialize(&settings.hotkey);
    text.push_str(&format!("hotkey={shortcut}\n"));
    text
}
