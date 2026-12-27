use std::{error::Error, fmt, io, path::PathBuf};

/// A launchable Start Menu entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEntry {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug)]
pub enum AppError {
    NoStartMenu,
    Launch { path: PathBuf, source: io::Error },
    Hotkey(String),
    Ui(String),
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
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Launch { source, .. } => Some(source),
            Self::NoStartMenu | Self::Hotkey(_) | Self::Ui(_) => None,
        }
    }
}
