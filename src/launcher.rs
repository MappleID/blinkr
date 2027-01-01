//! Opens apps through the Windows shell.

use std::{
    env,
    ffi::OsString,
    io,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    ptr,
};

use windows_sys::Win32::{
    Foundation::{ERROR_CANCELLED, GetLastError},
    UI::{
        Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

use crate::types::{AppEntry, AppError};

/// Opens the app's shortcut through the Windows shell without waiting for it.
pub fn launch(app: &AppEntry) -> Result<(), AppError> {
    open::that_detached(&app.path).map_err(|source| failed(&app.path, source))
}

/// Starts a desktop program elevated. False if the user declined the prompt.
pub fn run_as_admin(app: &AppEntry) -> Result<bool, AppError> {
    if !can_elevate(&app.path) {
        return Err(AppError::Shell(format!(
            "{} cannot be run as administrator: only desktop programs can",
            app.name
        )));
    }
    let verb = wide(Path::new("runas"));
    let file = wide(&app.path);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // Failures are reported in our window, not in a dialog of the shell's.
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ptr(),
        lpFile: file.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..SHELLEXECUTEINFOW::default()
    };
    // SAFETY: `info` is sized correctly and its strings are NUL-terminated and
    // outlive the call, which SEE_MASK_NOASYNC keeps on this thread.
    if unsafe { ShellExecuteExW(ptr::from_mut(&mut info)) } != 0 {
        return Ok(true);
    }
    // SAFETY: only reads this thread's last error, set by the call above.
    match unsafe { GetLastError() } {
        ERROR_CANCELLED => Ok(false),
        code => Err(failed(&app.path, io::Error::from_raw_os_error(code as i32))),
    }
}

/// Opens Explorer with the app's shortcut selected.
pub fn open_location(app: &AppEntry) -> Result<(), AppError> {
    if is_shell_name(&app.path) {
        return Err(AppError::Shell(format!(
            "{} is a Store app and has no file location",
            app.name
        )));
    }
    // Explorer would open some other folder for a file that is gone.
    if !app.path.exists() {
        return Err(failed(&app.path, io::ErrorKind::NotFound.into()));
    }
    let root = env::var_os("SystemRoot")
        .ok_or_else(|| AppError::Shell("SystemRoot is not set".to_owned()))?;
    Command::new(PathBuf::from(root).join("explorer.exe"))
        .raw_arg(select_argument(&app.path))
        .spawn()
        .map(drop)
        .map_err(|source| failed(&app.path, source))
}

/// Quoted as Explorer wants it; a Windows path cannot contain a quote.
fn select_argument(path: &Path) -> OsString {
    let mut argument = OsString::from("/select,\"");
    argument.push(path);
    argument.push("\"");
    argument
}

/// Store apps are named rather than being files.
fn is_shell_name(path: &Path) -> bool {
    path.to_str().is_some_and(|path| path.starts_with("shell:"))
}

fn can_elevate(path: &Path) -> bool {
    !is_shell_name(path)
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
}

fn wide(text: &Path) -> Vec<u16> {
    text.as_os_str().encode_wide().chain([0]).collect()
}

fn failed(path: &Path, source: io::Error) -> AppError {
    AppError::Launch {
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(path: &str) -> AppEntry {
        AppEntry {
            name: "x".to_owned(),
            path: path.into(),
        }
    }

    // Only refusals are run, so nothing is ever started or elevated.
    #[test]
    fn only_shortcut_files_can_be_elevated() {
        assert!(can_elevate(Path::new(r"C:\a\Tool.LNK")));
        for path in [r"C:\a\Game.url", r"shell:AppsFolder\Family!App"] {
            assert!(matches!(run_as_admin(&app(path)), Err(AppError::Shell(_))));
        }
    }

    #[test]
    fn a_location_needs_a_file_that_exists() {
        let store = app(r"shell:AppsFolder\Family!App");
        assert!(matches!(open_location(&store), Err(AppError::Shell(_))));
        let gone = app(r"C:\blinkr-no-such-folder\gone.lnk");
        assert!(matches!(open_location(&gone), Err(AppError::Launch { .. })));
    }

    #[test]
    fn the_selected_path_is_quoted() {
        assert_eq!(
            select_argument(Path::new(r"C:\a b, c\d.lnk")),
            r#"/select,"C:\a b, c\d.lnk""#
        );
    }
}
