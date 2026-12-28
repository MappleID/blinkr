use std::{error::Error, fmt, io, path::PathBuf};

/// A launchable Start Menu entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

/// The typeface used by the launcher window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontChoice {
    Standard,
    Monospace,
    SegoeUi,
    #[default]
    ShareTechMono,
    Vt323,
    Audiowide,
    BubblegumSans,
}

/// The window's colour scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    // Solid colours.
    #[default]
    Matrix,
    Amber,
    Ice,
    Graphite,
    // Gradients.
    Synthwave,
    Sunset,
    Ocean,
}

/// Which list shows before anything is typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListMode {
    #[default]
    All,
    Recents,
}

/// An app icon as unpremultiplied RGBA, row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

/// User preferences that persist between runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub font: FontChoice,
    /// Body text size in points, within `MIN_FONT_SIZE..=MAX_FONT_SIZE`.
    pub font_size: u8,
    pub theme: Theme,
    pub list_mode: ListMode,
    /// Also list uninstallers, help links and the like under All Apps.
    pub show_extras: bool,
    /// Leave built-in Windows utilities out of All Apps.
    pub hide_windows_tools: bool,
}

pub const MIN_FONT_SIZE: u8 = 12;
pub const MAX_FONT_SIZE: u8 = 22;
pub const DEFAULT_FONT_SIZE: u8 = 14;

impl Default for Settings {
    fn default() -> Self {
        Self {
            font: FontChoice::default(),
            font_size: DEFAULT_FONT_SIZE,
            theme: Theme::default(),
            list_mode: ListMode::default(),
            show_extras: false,
            hide_windows_tools: false,
        }
    }
}

#[derive(Debug)]
pub enum AppError {
    NoStartMenu,
    Launch { path: PathBuf, source: io::Error },
    Hotkey(String),
    Ui(String),
    Settings { path: PathBuf, source: io::Error },
    Autostart(String),
    Icon(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStartMenu => write!(f, "no readable Start Menu folder"),
            Self::Launch { path, source } => {
                write!(f, "failed to launch {}: {source}", path.display())
            }
            Self::Hotkey(message) => write!(f, "hotkey error: {message}"),
            Self::Ui(message) => write!(f, "UI error: {message}"),
            Self::Settings { path, source } => {
                write!(f, "settings file {}: {source}", path.display())
            }
            Self::Autostart(message) => write!(f, "startup option: {message}"),
            Self::Icon(message) => write!(f, "icons: {message}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Launch { source, .. } | Self::Settings { source, .. } => Some(source),
            Self::NoStartMenu
            | Self::Hotkey(_)
            | Self::Ui(_)
            | Self::Autostart(_)
            | Self::Icon(_) => None,
        }
    }
}
