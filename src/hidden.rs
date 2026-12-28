//! Remembers which apps the user chose to hide from the list.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{settings, types::AppError};

const FILE_NAME: &str = "hidden.txt";

/// Shortcut paths the user hid.
pub fn load() -> Result<Vec<PathBuf>, AppError> {
    load_from(&settings::data_path(FILE_NAME)?)
}

/// Replaces the saved list.
pub fn save(paths: &[PathBuf]) -> Result<(), AppError> {
    save_to(&settings::data_path(FILE_NAME)?, paths)
}

fn load_from(file: &Path) -> Result<Vec<PathBuf>, AppError> {
    match fs::read(file) {
        Ok(bytes) => Ok(String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .lines()
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(AppError::Settings {
            path: file.to_path_buf(),
            source,
        }),
    }
}

fn save_to(file: &Path, paths: &[PathBuf]) -> Result<(), AppError> {
    let failed = |source| AppError::Settings {
        path: file.to_path_buf(),
        source,
    };
    let mut text = String::new();
    for path in paths {
        let line = path.to_str().ok_or_else(|| {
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

    #[test]
    fn saves_every_path_and_reports_errors() {
        let dir = env::temp_dir().join(format!("launcher-hidden-{}", process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        let file = dir.join("nested").join(FILE_NAME);
        assert!(load_from(&file).unwrap().is_empty());

        let mut paths = vec![PathBuf::from(r"C:\a b\é.lnk")];
        paths.extend((0..20).map(|index| PathBuf::from(format!("{index}.lnk"))));
        save_to(&file, &paths).unwrap();
        assert_eq!(load_from(&file).unwrap(), paths);

        save_to(&file, &[]).unwrap();
        assert!(load_from(&file).unwrap().is_empty());
        assert_eq!(fs::read_dir(dir.join("nested")).unwrap().count(), 1);

        assert!(matches!(load_from(&dir), Err(AppError::Settings { .. })));
        assert!(matches!(
            save_to(&dir.join("nested"), &paths),
            Err(AppError::Settings { .. })
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}
