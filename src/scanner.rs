use std::{env, ffi::OsString, fs, os::windows::ffi::OsStringExt, path::Path, path::PathBuf};

use windows::{Win32::System::Com::CoTaskMemFree, core::PWSTR};

use crate::types::{AppEntry, AppError};

mod games;
mod packaged;

const START_MENU: &str = r"Microsoft\Windows\Start Menu\Programs";

/// Indexes Start Menu shortcuts, game shortcuts and Store apps, sorted by name.
pub fn scan() -> Result<Vec<AppEntry>, AppError> {
    let roots: Vec<PathBuf> = ["ProgramData", "APPDATA"]
        .into_iter()
        .filter_map(|variable| {
            let base = env::var_os(variable);
            if base.is_none() {
                eprintln!("environment variable {variable} is not set");
            }
            base.map(|base| PathBuf::from(base).join(START_MENU))
        })
        .collect();
    let mut apps = scan_roots(&roots)?;
    apps.extend(games::desktop_shortcuts());
    apps.extend(packaged::apps());
    Ok(merge(apps))
}

fn scan_roots(roots: &[PathBuf]) -> Result<Vec<AppEntry>, AppError> {
    let mut apps = Vec::new();
    let mut pending = Vec::new();
    let mut any_root_readable = false;

    for root in roots {
        any_root_readable |= read_folder(root, &mut pending, &mut apps);
    }
    if !any_root_readable {
        return Err(AppError::NoStartMenu);
    }
    while let Some(folder) = pending.pop() {
        read_folder(&folder, &mut pending, &mut apps);
    }
    Ok(merge(apps))
}

/// Sorts by name and keeps one entry per name, preferring `.lnk` files, then
/// game shortcuts, then Store apps.
fn merge(mut apps: Vec<AppEntry>) -> Vec<AppEntry> {
    // The path breaks ties, so the surviving duplicate does not depend on walk order.
    apps.sort_by_cached_key(|app| (app.name.to_lowercase(), rank(&app.path), app.path.clone()));
    apps.dedup_by_key(|app| app.name.to_lowercase());
    apps
}

fn rank(path: &Path) -> u8 {
    if packaged::is_packaged(path) {
        2
    } else if games::is_url_file(path) {
        1
    } else {
        0
    }
}

/// Copies a string the shell allocated, then frees it.
fn take_string(text: PWSTR) -> OsString {
    if text.is_null() {
        return OsString::new();
    }
    // SAFETY: a non-null `text` is a NUL-terminated string that the shell
    // allocated with CoTaskMemAlloc. The caller hands over ownership, so it is
    // read before being freed exactly once.
    unsafe {
        let copy = OsString::from_wide(text.as_wide());
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        copy
    }
}

/// Collects one folder's subfolders and shortcuts; returns `false` if it cannot be opened.
fn read_folder(folder: &Path, pending: &mut Vec<PathBuf>, apps: &mut Vec<AppEntry>) -> bool {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("cannot read folder {}: {error}", folder.display());
            return false;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                eprintln!("cannot read an entry in {}: {error}", folder.display());
                continue;
            }
        };
        let path = entry.path();
        // `file_type` does not follow links, so junctions cannot cause a cycle.
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => pending.push(path),
            Ok(_) => apps.extend(shortcut(path)),
            Err(error) => eprintln!("cannot inspect {}: {error}", path.display()),
        }
    }
    true
}

/// A `.lnk` file, or a `.url` file that starts a game.
fn shortcut(path: PathBuf) -> Option<AppEntry> {
    if !path.extension()?.eq_ignore_ascii_case("lnk") {
        return games::shortcut(path);
    }
    let name = path.file_stem()?.to_string_lossy().into_owned();
    Some(AppEntry { name, path })
}

#[cfg(test)]
mod tests;
