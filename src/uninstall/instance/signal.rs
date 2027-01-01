//! A named event through which a second copy asks the first to show itself.

use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr, thread,
};

use windows_sys::Win32::{
    Foundation::WAIT_OBJECT_0,
    System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
};

/// The listener only waits, so it needs very little stack.
const STACK: usize = 64 * 1024;

/// A handle to the event; `None` if it could not be opened.
pub struct ShowSignal(Option<OwnedHandle>);

impl ShowSignal {
    /// Creates or opens the event. `name` must end in NUL.
    pub(super) fn open(name: &[u16]) -> Self {
        // SAFETY: `name` is NUL-terminated (see `wide`), default security is
        // asked for, and the event resets itself after releasing one waiter.
        let handle = unsafe { CreateEventW(ptr::null(), 0, 0, name.as_ptr()) };
        if handle.is_null() {
            eprintln!("no show signal: {}", io::Error::last_os_error());
            return Self(None);
        }
        // SAFETY: the handle is new, non-null and owned by nothing else.
        Self(Some(unsafe { OwnedHandle::from_raw_handle(handle) }))
    }

    /// Asks the listener to show its window, and lets it take the foreground.
    /// False if it could not be asked.
    pub(super) fn raise(&self) -> bool {
        let Some(handle) = &self.0 else {
            return false;
        };
        // SAFETY: takes no pointers. It fails if this process may not give the
        // foreground away, and the window is then shown all the same.
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
        // SAFETY: the handle is open for as long as `self` is.
        let raised = unsafe { SetEvent(handle.as_raw_handle()) } != 0;
        if !raised {
            eprintln!("could not reach Blinkr: {}", io::Error::last_os_error());
        }
        raised
    }

    /// Calls `on_show` on a thread of its own each time the event is raised.
    /// The thread sleeps in between and ends with the process.
    pub fn listen(self, on_show: impl Fn() + Send + 'static) -> io::Result<()> {
        let Some(handle) = self.0 else {
            return Ok(());
        };
        thread::Builder::new()
            .name("show-signal".to_owned())
            .stack_size(STACK)
            .spawn(move || {
                while wait(&handle, INFINITE) {
                    on_show();
                }
            })
            .map(drop)
    }
}

/// True if the event was raised within `milliseconds`.
fn wait(handle: &OwnedHandle, milliseconds: u32) -> bool {
    // SAFETY: the handle is open while it is borrowed.
    unsafe { WaitForSingleObject(handle.as_raw_handle(), milliseconds) == WAIT_OBJECT_0 }
}

#[cfg(test)]
impl ShowSignal {
    /// Takes a pending raise, without waiting.
    pub(super) fn raised(&self) -> bool {
        self.0.as_ref().is_some_and(|handle| wait(handle, 0))
    }
}

#[cfg(test)]
mod tests {
    use std::{process, sync::mpsc, time::Duration};

    use super::{super::wide, *};

    #[test]
    fn the_listener_hears_every_raise() {
        let name = wide(&format!(r"Local\Blinkr.test.listen.{}", process::id()));
        let (sender, heard) = mpsc::channel();
        let first = ShowSignal::open(&name);
        let second = ShowSignal::open(&name);
        // Raised before anyone listens, so it must be remembered.
        second.raise();
        first
            .listen(move || {
                let _ = sender.send(());
            })
            .unwrap();
        heard.recv_timeout(Duration::from_secs(30)).unwrap();
        second.raise();
        heard.recv_timeout(Duration::from_secs(30)).unwrap();
    }
}
