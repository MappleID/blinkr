//! Loads and saves user preferences.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};

use crate::types::{AppError, FontChoice, ListMode, MAX_FONT_SIZE, MIN_FONT_SIZE, Settings, Theme};

const FOLDER: &str = "blinkr";
const FILE_NAME: &str = "settings.txt";

/// Reads the saved preferences; defaults when none were saved.
pub fn load() -> Result<Settings, AppError> {
    load_from(&settings_path()?)
}

/// Writes the preferences to disk.
pub fn save(settings: &Settings) -> Result<(), AppError> {
    save_to(&settings_path()?, settings)
}

fn settings_path() -> Result<PathBuf, AppError> {
    data_path(FILE_NAME)
}

/// Where the launcher keeps the file called `name`.
pub(crate) fn data_path(name: &str) -> Result<PathBuf, AppError> {
    match env::var_os("APPDATA").filter(|dir| !dir.is_empty()) {
        Some(dir) => Ok(PathBuf::from(dir).join(FOLDER).join(name)),
        None => Err(AppError::Settings {
            path: PathBuf::from(name),
            source: io::Error::new(io::ErrorKind::NotFound, "APPDATA is not set"),
        }),
    }
}

fn load_from(path: &Path) -> Result<Settings, AppError> {
    match fs::read(path) {
        // Lossy decoding keeps a damaged line from spoiling the others.
        Ok(bytes) => Ok(parse(&String::from_utf8_lossy(&bytes))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(source) => Err(AppError::Settings {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn save_to(path: &Path, settings: &Settings) -> Result<(), AppError> {
    write_atomically(path, &serialize(settings)).map_err(|source| AppError::Settings {
        path: path.to_path_buf(),
        source,
    })
}

/// Replaces `path` through a synced temporary file, so it is never half written.
pub(crate) fn write_atomically(path: &Path, contents: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temp = path.with_extension(format!("{}.tmp", process::id()));
    let result = write_synced(&temp, contents).and_then(|()| fs::rename(&temp, path));
    let Err(error) = result else {
        return Ok(());
    };
    match fs::remove_file(&temp) {
        Err(cleanup) if cleanup.kind() != io::ErrorKind::NotFound => Err(io::Error::new(
            error.kind(),
            format!("{error}; the temporary file also remains: {cleanup}"),
        )),
        _ => Err(error),
    }
}

fn write_synced(path: &Path, contents: &str) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

fn parse(text: &str) -> Settings {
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
            _ => {}
        }
    }
    settings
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

fn serialize(settings: &Settings) -> String {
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
    format!(
        "font={font}\nfont_size={}\ntheme={theme}\nlist={list}\nshow_extras={}\n\
         hide_windows_tools={}\n",
        settings.font_size, settings.show_extras, settings.hide_windows_tools
    )
}

#[cfg(test)]
mod tests;
