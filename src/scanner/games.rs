//! Game shortcuts that open through a store client.

use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

use windows::{
    Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_PublicDesktop, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    },
    core::GUID,
};

use crate::types::AppEntry;

/// URL beginnings, in lower case, that game clients use to start a game.
const LAUNCH_URLS: &[&str] = &[
    "steam://rungameid/",
    "steam://run/",
    "com.epicgames.launcher://apps/",
    "uplay://",
    "battlenet://",
    "origin://",
    "origin2://",
    "link2ea://",
    "amazon-games://play/",
    "goggalaxy://",
    "heroic://launch",
];

/// Real `.url` files are a few hundred bytes.
const MAX_BYTES: u64 = 64 * 1024;

pub(super) fn is_url_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("url"))
}

/// The entry for `path` if it is a `.url` file that starts a game.
pub(super) fn shortcut(path: PathBuf) -> Option<AppEntry> {
    if !is_url_file(&path) {
        return None;
    }
    match read(&path) {
        Ok(bytes) if starts_a_game(&decode(&bytes)) => {
            let name = path.file_stem()?.to_string_lossy().into_owned();
            Some(AppEntry { name, path })
        }
        Ok(_) => None,
        Err(error) => {
            eprintln!("cannot read {}: {error}", path.display());
            None
        }
    }
}

/// Game shortcuts lying directly on the user's and the public Desktop. Other
/// desktop files are left out.
pub(super) fn desktop_shortcuts() -> Vec<AppEntry> {
    [FOLDERID_Desktop, FOLDERID_PublicDesktop]
        .iter()
        .filter_map(known_folder)
        .flat_map(|folder| shortcuts_in(&folder))
        .collect()
}

/// Follows redirection, such as a Desktop kept in OneDrive.
fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: `id` points to a GUID that outlives the call, and no token is passed.
    match unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) } {
        Ok(path) => Some(PathBuf::from(super::take_string(path))),
        Err(error) => {
            eprintln!("cannot locate a Desktop folder: {error}");
            None
        }
    }
}

fn shortcuts_in(folder: &Path) -> Vec<AppEntry> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                eprintln!("cannot read folder {}: {error}", folder.display());
            }
            return Vec::new();
        }
    };
    entries
        .filter_map(|entry| match entry {
            Ok(entry) => shortcut(entry.path()),
            Err(error) => {
                eprintln!("cannot read an entry in {}: {error}", folder.display());
                None
            }
        })
        .collect()
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(MAX_BYTES).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// UTF-16 with a byte order mark, otherwise UTF-8 or an ASCII-compatible page.
fn decode(bytes: &[u8]) -> String {
    if let Some(wide) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = wide
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

/// Whether the `[InternetShortcut]` section's URL asks a game client to start.
fn starts_a_game(contents: &str) -> bool {
    let mut in_section = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            in_section = line.eq_ignore_ascii_case("[InternetShortcut]");
        } else if in_section
            && let Some((key, url)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("URL")
        {
            let url = url.trim().to_ascii_lowercase();
            return LAUNCH_URLS.iter().any(|start| url.starts_with(start));
        }
    }
    false
}

#[cfg(test)]
mod tests;
