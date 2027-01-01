//! Removes Blinkr from this PC.

use std::{env, process};

use crate::{autostart, settings, types::AppError};

mod data;
mod helper;
mod instance;

pub use instance::{ShowSignal, claim};

/// Removes the sign-in entry and saved files, and arranges for this program
/// file to be deleted once the process has exited. The caller must then quit
/// without saving anything.
pub fn run() -> Result<(), AppError> {
    let exe = env::current_exe().map_err(|error| failure("could not find this program", error))?;
    let settings_file = settings::data_path("settings.txt")?;
    let Some(folder) = settings_file.parent() else {
        return Err(AppError::Uninstall("no data folder".to_owned()));
    };
    // Another copy would keep the program locked and write its files back.
    if instance::others_running()? {
        return Err(AppError::Uninstall(
            "another Blinkr is running; quit it with Ctrl+Q, then try again".to_owned(),
        ));
    }
    // False when the entry starts some other copy, which keeps it.
    if autostart::is_enabled()? {
        autostart::set_enabled(false)?;
    }
    data::remove(folder)?;
    // Last: once started, it waits to delete the program whatever happens.
    helper::delete_after_exit(&exe, process::id()).map(|_| ())
}

fn failure(action: &str, error: impl std::fmt::Display) -> AppError {
    AppError::Uninstall(format!("{action}: {error}"))
}
