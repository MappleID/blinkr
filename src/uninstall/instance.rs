//! Keeps to one running Blinkr, through a shared named mutex.

use std::{
    io, ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, GetLastError,
        HANDLE,
    },
    System::Threading::{CreateMutexW, OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE},
};

use super::failure;
use crate::types::AppError;

mod signal;

pub use signal::ShowSignal;

const SHOW: &str = r"Local\Blinkr.show";
const NAME: &str = r"Local\Blinkr.running";

/// This process's handle to the mutex; null when it holds none.
static MARK: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(ptr::null_mut());

/// Marks this process as the running Blinkr until it exits, and returns the
/// signal it is to listen on. `None` if another one is running already; that
/// one is asked to show itself, unless `quiet`. One that cannot be asked, such
/// as a copy running as administrator, does not stop this one from starting.
pub fn claim(quiet: bool) -> Option<ShowSignal> {
    let (mark, signal) = claim_named(&wide(NAME), &wide(SHOW), quiet)?;
    close(MARK.swap(mark, Ordering::SeqCst));
    Some(signal)
}

/// `claim` with the names given. Both must end in NUL.
fn claim_named(mutex: &[u16], event: &[u16], quiet: bool) -> Option<(HANDLE, ShowSignal)> {
    // Before the mutex: whoever finds the mutex taken then shares this event
    // with its owner, and a raise is kept until the owner listens.
    let signal = ShowSignal::open(event);
    let mark = create(mutex);
    // SAFETY: only reads this thread's last error, set by the call in `create`.
    let code = unsafe { GetLastError() };
    // Access is denied to a mutex made by a copy running as administrator.
    let taken = if mark.is_null() {
        code == ERROR_ACCESS_DENIED
    } else {
        code == ERROR_ALREADY_EXISTS
    };
    if !taken {
        if mark.is_null() {
            eprintln!("could not mark Blinkr as running");
        }
        return Some((mark, signal));
    }
    close(mark);
    if quiet || signal.raise() {
        return None;
    }
    // Opening the program must never do nothing at all.
    Some((ptr::null_mut(), signal))
}

/// Marks this process as a running Blinkr until it exits.
fn mark_running() {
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

    #[test]
    fn a_first_copy_that_cannot_be_asked_does_not_stop_a_second() {
        let mutex = wide(&format!(r"Local\Blinkr.test.deaf.{}", process::id()));
        let event = wide(&format!(r"Local\Blinkr.test.deaf.show.{}", process::id()));
        // A mutex under the event's name makes the event impossible to open,
        // as another account's rights would.
        let blocker = create(&event);
        let mark = create(&mutex);
        let (second, _) = claim_named(&mutex, &event, false).unwrap();
        assert!(second.is_null());
        assert!(claim_named(&mutex, &event, true).is_none());
        close(mark);
        close(blocker);
    }

    #[test]
    fn a_second_claim_raises_the_first_unless_quiet() {
        let mutex = wide(&format!(r"Local\Blinkr.test.one.{}", process::id()));
        let event = wide(&format!(r"Local\Blinkr.test.show.{}", process::id()));
        let (mark, signal) = claim_named(&mutex, &event, false).unwrap();
        assert!(!signal.raised());
        assert!(claim_named(&mutex, &event, true).is_none());
        assert!(!signal.raised(), "a quiet start at sign-in stays quiet");
        assert!(claim_named(&mutex, &event, false).is_none());
        assert!(signal.raised());
        close(mark);
        assert!(
            claim_named(&mutex, &event, false)
                .map(|(mark, _)| close(mark))
                .is_some()
        );
    }
}
