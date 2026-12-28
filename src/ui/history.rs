//! The recently launched apps and any trouble reading or saving them.

use std::path::{Path, PathBuf};

use crate::{recents, types::AppError};

pub(super) struct History {
    /// Shortcut paths, most recently launched first.
    pub(super) paths: Vec<PathBuf>,
    /// Kept until a later save works, so it survives the window hiding.
    pub(super) error: Option<AppError>,
    record: Record,
}

/// Moves a path to the front of the list and saves it.
type Record = fn(&mut Vec<PathBuf>, &Path) -> Result<(), AppError>;

impl History {
    pub(super) fn load() -> Self {
        let mut history = Self::with(Vec::new(), recents::record);
        match recents::load() {
            Ok(paths) => history.paths = paths,
            Err(error) => history.error = Some(error),
        }
        history
    }

    pub(super) fn with(paths: Vec<PathBuf>, record: Record) -> Self {
        Self {
            paths,
            error: None,
            record,
        }
    }

    pub(super) fn record(&mut self, path: &Path) {
        self.error = (self.record)(&mut self.paths, path).err();
    }
}
