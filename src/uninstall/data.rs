//! Deletes the files Blinkr writes, and nothing else.

use std::{fs, io, path::Path};

use super::failure;
use crate::types::AppError;

const STEMS: [&str; 3] = ["settings", "recents", "hidden"];

/// Removes Blinkr's files from `folder`, then the folder if that emptied it.
pub(super) fn remove(folder: &Path) -> Result<(), AppError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(failure("could not read the data folder", error)),
    };
    for entry in entries {
        let entry = entry.map_err(|error| failure("could not read the data folder", error))?;
        if entry.file_name().to_str().is_some_and(is_ours) {
            fs::remove_file(entry.path())
                .map_err(|error| failure("could not delete a saved file", error))?;
        }
    }
    match fs::remove_dir(folder) {
        Err(error) if error.kind() != io::ErrorKind::DirectoryNotEmpty => {
            Err(failure("could not remove the data folder", error))
        }
        _ => Ok(()),
    }
}

/// `<stem>.txt`, or a `<stem>.<process id>.tmp` left by an interrupted save.
fn is_ours(name: &str) -> bool {
    STEMS.iter().any(|stem| {
        let Some(rest) = name
            .strip_prefix(stem)
            .and_then(|rest| rest.strip_prefix('.'))
        else {
            return false;
        };
        rest == "txt"
            || rest
                .strip_suffix(".tmp")
                .is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    })
}

#[cfg(test)]
mod tests {
    use std::{env, path::PathBuf, process};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("blinkr-uninstall-{name}-{}", process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn only_our_files_go_and_others_keep_the_folder() {
        let dir = temp_dir("others");
        let ours = ["settings.txt", "recents.txt", "hidden.txt", "hidden.12.tmp"];
        let theirs = ["notes.txt", "settings.txt.bak", "settings.old.tmp"];
        for name in ours.iter().chain(&theirs) {
            fs::write(dir.join(name), "x").unwrap();
        }
        fs::create_dir(dir.join("sub")).unwrap();
        remove(&dir).unwrap();
        assert!(ours.iter().all(|name| !dir.join(name).exists()));
        assert!(theirs.iter().all(|name| dir.join(name).exists()));
        assert!(dir.join("sub").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_emptied_or_missing_folder_is_fine() {
        let dir = temp_dir("empty");
        fs::write(dir.join("settings.txt"), "x").unwrap();
        remove(&dir).unwrap();
        assert!(!dir.exists());
        remove(&dir).unwrap();
    }
}
