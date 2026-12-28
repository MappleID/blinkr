//! Tells whether another Blinkr is running, through a shared named mutex.

use std::{
    io, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, GetLastError, HANDLE},
    System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
};

use super::failure;
use crate::types::AppError;

const NAME: &str = r"Local\Blinkr.running";

/// This process's handle to the mutex; null when it holds none.
static MARK: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(ptr::null_mut());

/// Marks this process as a running Blinkr until it exits.
pub fn mark_running() {
    let handle = create(&wide(NAME));
    if handle.is_null() {
        eprintln!("could not mark Blinkr as running");
    }
    close(MARK.swap(handle, Ordering::SeqCst));
}

/// True when some other process carries the mark.
pub(super) fn others_running() -> Result<bool, AppError> {
    // The mutex lives while any handle does, so drop ours before looking.
    close(MARK.swap(ptr::null_mut(), Ordering::SeqCst));
    let found = exists(&wide(NAME));
    mark_running();
    found.map_err(|error| failure("could not check for another Blinkr", error))
}

fn wide(name: &str) -> Vec<u16> {
    name.encode_utf16().chain([0]).collect()
}

/// `name` must end in NUL.
fn create(name: &[u16]) -> HANDLE {
    // SAFETY: `name` is NUL-terminated (see `wide`) and default security is asked for.
    unsafe { CreateMutexW(ptr::null(), 0, name.as_ptr()) }
}

/// `name` must end in NUL.
fn exists(name: &[u16]) -> io::Result<bool> {
    // SAFETY: `name` is NUL-terminated (see `wide`).
    let handle = unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr()) };
    if handle.is_null() {
        // SAFETY: only reads this thread's last error, set by the call above.
        let code = unsafe { GetLastError() };
        // Only "no such mutex" proves that nobody else is running.
        return if code == ERROR_FILE_NOT_FOUND {
            Ok(false)
        } else {
            Err(io::Error::from_raw_os_error(code as i32))
        };
    }
    close(handle);
    Ok(true)
}

fn close(handle: HANDLE) {
    if handle.is_null() {
        return;
    }
    // SAFETY: the handle is non-null, owned by the caller and closed only here.
    if unsafe { CloseHandle(handle) } == 0 {
        eprintln!("could not release the running mark");
    }
}

#[cfg(test)]
mod tests {
    use std::process;

    use super::*;

    #[test]
    fn the_mark_is_seen_only_while_a_handle_is_open() {
        let name = wide(&format!(r"Local\Blinkr.test.{}", process::id()));
        assert!(!exists(&name).unwrap());
        let handle = create(&name);
        assert!(exists(&name).unwrap());
        close(handle);
        assert!(!exists(&name).unwrap());
    }
}
