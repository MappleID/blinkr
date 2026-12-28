//! Loads and saves user preferences.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process,
};

use crate::types::{AppError, Settings};
use format::{parse, serialize};
pub(crate) use geometry::clamp_layout;

mod format;
mod geometry;
mod hotkey;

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

#[cfg(test)]
mod tests;
