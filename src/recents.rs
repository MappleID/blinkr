//! Remembers which apps were launched last.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{settings, types::AppError};

const FILE_NAME: &str = "recents.txt";
const LIMIT: usize = 10;

/// Shortcut paths, most recently launched first.
pub fn load() -> Result<Vec<PathBuf>, AppError> {
    load_from(&settings::data_path(FILE_NAME)?)
}

/// Moves `path` to the front of `recents` and saves the list.
pub fn record(recents: &mut Vec<PathBuf>, path: &Path) -> Result<(), AppError> {
    promote(recents, path);
    save_to(&settings::data_path(FILE_NAME)?, recents)
}

fn promote(recents: &mut Vec<PathBuf>, path: &Path) {
    recents.retain(|recent| recent != path);
    recents.insert(0, path.to_path_buf());
    recents.truncate(LIMIT);
}

fn load_from(file: &Path) -> Result<Vec<PathBuf>, AppError> {
    match fs::read(file) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .lines()
            .filter(|line| !line.is_empty())
            .take(LIMIT)
            .map(PathBuf::from)
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(AppError::Settings {
            path: file.to_path_buf(),
            source,
        }),
    }
}

fn save_to(file: &Path, recents: &[PathBuf]) -> Result<(), AppError> {
    let failed = |source| AppError::Settings {
        path: file.to_path_buf(),
        source,
    };
    let mut text = String::new();
    for recent in recents {
        let line = recent.to_str().ok_or_else(|| {
            failed(io::Error::new(
                io::ErrorKind::InvalidData,
                "an app path is not valid Unicode",
            ))
        })?;
        text.push_str(line);
        text.push('\n');
    }
    settings::write_atomically(file, &text).map_err(failed)
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("launcher-recents-{name}-{}", process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        dir
    }

    #[test]
    fn newest_is_first_without_duplicates_and_at_most_ten() {
        let mut recents = Vec::new();
        for index in 0..12 {
            promote(&mut recents, Path::new(&format!("{index}.lnk")));
        }
        assert_eq!(recents.len(), LIMIT);
        promote(&mut recents, Path::new("5.lnk"));
        assert_eq!(recents.len(), LIMIT);
        assert_eq!(recents.first(), Some(&PathBuf::from("5.lnk")));
        assert_eq!(recents.get(1), Some(&PathBuf::from("11.lnk")));
        let fives = recents.iter().filter(|path| *path == Path::new("5.lnk"));
        assert_eq!(fives.count(), 1);
    }

    #[test]
    fn saves_and_loads_in_order() {
        let dir = temp_dir("round-trip");
        let file = dir.join("nested").join(FILE_NAME);
        assert!(load_from(&file).unwrap().is_empty());
        let recents = vec![PathBuf::from(r"C:\a b\é.lnk"), PathBuf::from("b.lnk")];
        save_to(&file, &recents).unwrap();
        assert_eq!(load_from(&file).unwrap(), recents);
        assert!(matches!(load_from(&dir), Err(AppError::Settings { .. })));
        assert!(save_to(&dir.join("nested"), &recents).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
