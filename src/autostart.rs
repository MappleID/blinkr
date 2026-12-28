//! Controls whether the launcher starts when the user signs in.

use std::{env, ffi::OsString};

use windows_registry::{CURRENT_USER, HSTRING, Key};

use crate::types::AppError;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "Blinkr";
const STARTUP_FLAG: &str = "--startup";
/// `HRESULT` form of the Win32 `ERROR_FILE_NOT_FOUND` code.
const NOT_FOUND: i32 = 0x8007_0002_u32 as i32;

/// True when the sign-in entry exists and starts this executable.
pub fn is_enabled() -> Result<bool, AppError> {
    let exe = current_exe()?;
    let command = absent_as_none(
        CURRENT_USER
            .open(RUN_KEY)
            .and_then(|key: Key| key.get_string(VALUE_NAME)),
    )
    .map_err(|error| failure("could not read the sign-in entry", error))?;
    Ok(command.is_some_and(|command| points_at(&command, &exe)))
}

/// Adds or removes the sign-in entry.
pub fn set_enabled(enabled: bool) -> Result<(), AppError> {
    let key = CURRENT_USER
        .create(RUN_KEY)
        .map_err(|error| failure("could not open the sign-in key", error))?;
    if enabled {
        let command = HSTRING::from(startup_command(&current_exe()?));
        key.set_hstring(VALUE_NAME, &command)
            .map_err(|error| failure("could not save the sign-in entry", error))
    } else {
        absent_as_none(key.remove_value(VALUE_NAME))
            .map(|_| ())
            .map_err(|error| failure("could not remove the sign-in entry", error))
    }
}

/// True when this process was started by the sign-in entry.
pub fn launched_at_startup() -> bool {
    has_startup_flag(env::args_os().skip(1))
}

fn has_startup_flag(mut args: impl Iterator<Item = OsString>) -> bool {
    args.any(|arg| arg == STARTUP_FLAG)
}

fn current_exe() -> Result<String, AppError> {
    env::current_exe()
        .map_err(|error| failure("could not find this program", error))?
        .into_os_string()
        .into_string()
        .map_err(|_| AppError::Autostart("the program path is not valid Unicode".to_owned()))
}

fn startup_command(exe: &str) -> String {
    format!("\"{exe}\" {STARTUP_FLAG}")
}

/// Windows paths ignore case, so the comparison does too.
fn points_at(command: &str, exe: &str) -> bool {
    command.to_lowercase() == startup_command(exe).to_lowercase()
}

/// Turns a "does not exist" registry failure into `None`.
fn absent_as_none<T>(result: windows_registry::Result<T>) -> windows_registry::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.code().0 == NOT_FOUND => Ok(None),
        Err(error) => Err(error),
    }
}

fn failure(action: &str, error: impl std::fmt::Display) -> AppError {
    AppError::Autostart(format!("{action}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\Program Files\Launcher\launcher.exe";

    #[test]
    fn command_quotes_the_path_and_adds_the_flag() {
        assert_eq!(
            startup_command(EXE),
            "\"C:\\Program Files\\Launcher\\launcher.exe\" --startup"
        );
    }

    #[test]
    fn only_this_executable_counts_as_enabled() {
        assert!(points_at(&startup_command(EXE), EXE));
        assert!(points_at(&startup_command(&EXE.to_uppercase()), EXE));
        assert!(!points_at(&startup_command(r"C:\old\launcher.exe"), EXE));
        assert!(!points_at(EXE, EXE));
    }

    #[test]
    fn startup_flag_must_match_exactly() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        assert!(has_startup_flag(args(&["--startup"]).into_iter()));
        assert!(!has_startup_flag(args(&["--startup-now"]).into_iter()));
        assert!(!has_startup_flag(args(&[]).into_iter()));
    }

    #[test]
    fn missing_entry_is_not_an_error() {
        // Reads a key that does not exist; nothing is written.
        let missing = CURRENT_USER.open(r"Software\blinkr-no-such-key");
        assert!(matches!(absent_as_none(missing), Ok(None)));
    }
}
