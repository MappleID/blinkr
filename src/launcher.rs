use crate::types::{AppEntry, AppError};

/// Opens the app's shortcut through the Windows shell without waiting for it.
pub fn launch(app: &AppEntry) -> Result<(), AppError> {
    open::that_detached(&app.path).map_err(|source| AppError::Launch {
        path: app.path.clone(),
        source,
    })
}
