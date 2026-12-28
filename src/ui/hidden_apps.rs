//! The apps the user removed from All Apps, and any trouble saving them.

use std::path::PathBuf;

use crate::{hidden, types::AppError};

/// Replaces the saved list.
type Save = fn(&[PathBuf]) -> Result<(), AppError>;

pub(super) struct HiddenApps {
    pub(super) paths: Vec<PathBuf>,
    /// Kept until a later save works.
    pub(super) error: Option<AppError>,
    save: Save,
}

impl HiddenApps {
    pub(super) fn load() -> Self {
        let mut apps = Self::with(Vec::new(), hidden::save);
        match hidden::load() {
            Ok(paths) => apps.paths = paths,
            Err(error) => apps.error = Some(error),
        }
        apps
    }

    pub(super) fn with(paths: Vec<PathBuf>, save: Save) -> Self {
        Self {
            paths,
            error: None,
            save,
        }
    }

    pub(super) fn hide(&mut self, path: PathBuf) {
        if !self.paths.contains(&path) {
            self.paths.push(path);
        }
        self.store();
    }

    pub(super) fn restore_all(&mut self) {
        self.paths.clear();
        self.store();
    }

    fn store(&mut self) {
        self.error = (self.save)(&self.paths).err();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_once_and_restores() {
        let mut apps = HiddenApps::with(Vec::new(), |_| Ok(()));
        apps.hide("a.lnk".into());
        apps.hide("a.lnk".into());
        assert_eq!(apps.paths, [PathBuf::from("a.lnk")]);
        apps.restore_all();
        assert!(apps.paths.is_empty() && apps.error.is_none());
    }

    #[test]
    fn a_failed_save_is_kept_to_be_shown() {
        let mut apps = HiddenApps::with(Vec::new(), |_| Err(AppError::NoStartMenu));
        apps.hide("a.lnk".into());
        assert!(apps.error.is_some());
        assert_eq!(apps.paths.len(), 1);
    }
}
