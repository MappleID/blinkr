//! Reads shortcut icons from the Windows shell on a background thread.

mod bitmap;
mod shell;

use std::{
    path::PathBuf,
    ptr,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
};

use crate::types::{AppError, Icon};

/// One shortcut's icon, or why it could not be read.
pub type Loaded = (PathBuf, Result<Icon, AppError>);

/// Loads the icons of `paths` in order, calling `on_ready` after each is sent.
pub fn spawn_loader(
    paths: Vec<PathBuf>,
    on_ready: impl Fn() + Send + 'static,
) -> Result<Receiver<Loaded>, AppError> {
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new()
        .name("icon-loader".to_owned())
        .spawn(move || load_all(paths, &sender, on_ready))
        .map_err(|error| AppError::Icon(format!("cannot start the loader: {error}")))?;
    Ok(receiver)
}

fn load_all(paths: Vec<PathBuf>, sender: &Sender<Loaded>, on_ready: impl Fn()) {
    let com = Com::init();
    for path in paths {
        let icon = match &com {
            Ok(_) => shell::icon_handle(&path).and_then(|handle| bitmap::to_rgba(&handle)),
            Err(error) => Err(AppError::Icon(error.to_string())),
        };
        // A closed channel means nobody wants the rest.
        if sender.send((path, icon)).is_err() {
            return;
        }
        on_ready();
    }
}

/// COM stays initialised on this thread while the value lives.
struct Com;

impl Com {
    fn init() -> Result<Self, AppError> {
        let flags = COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE;
        // SAFETY: the reserved pointer is null and the flags are valid COINIT values.
        let status = unsafe { CoInitializeEx(ptr::null(), flags as u32) };
        if status < 0 {
            return Err(AppError::Icon(format!(
                "COM failed to start: {status:#010x}"
            )));
        }
        Ok(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: `Self` exists only after a successful CoInitializeEx on this
        // thread, and it never leaves the thread's `load_all` frame.
        unsafe { CoUninitialize() }
    }
}

#[cfg(test)]
mod tests {
    use std::{env, time::Duration};

    use super::*;

    #[test]
    fn loads_a_system_icon_and_reports_missing_files() {
        let windows = PathBuf::from(env::var_os("WINDIR").unwrap());
        let explorer = windows.join("explorer.exe");
        let paths = vec![windows.join("no-such-file.lnk"), explorer.clone()];
        let receiver = spawn_loader(paths, || {}).unwrap();
        let (_, missing) = receiver.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(matches!(missing, Err(AppError::Icon(_))));
        let (path, icon) = receiver.recv_timeout(Duration::from_secs(30)).unwrap();
        let icon = icon.unwrap();
        assert_eq!(path, explorer);
        assert!(icon.width >= 32);
        assert_eq!(icon.width, icon.height);
        assert_eq!(icon.rgba.len(), icon.width * icon.height * 4);
        assert!(
            icon.rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] != 0)
        );
        assert!(receiver.recv_timeout(Duration::from_secs(30)).is_err());
    }
}
