//! Lines frames up with the Windows compositor.

use std::{env, ffi::OsStr};

use windows_sys::Win32::Graphics::Dwm::DwmFlush;

/// Set to `off` to pace frames by timer alone.
const SWITCH: &str = "BLINKR_SYNC";

pub(super) fn enabled() -> bool {
    allows(env::var_os(SWITCH).as_deref())
}

fn allows(value: Option<&OsStr>) -> bool {
    value.is_none_or(|value| value != "off")
}

/// Sleeps until the compositor has taken the last frame. False if it could
/// not, so the caller has to pace by timer.
pub(super) fn wait_for_compositor() -> bool {
    // SAFETY: DwmFlush takes no arguments and only blocks the calling thread.
    let status = unsafe { DwmFlush() };
    status >= 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_off_switches_it_off() {
        assert!(allows(None));
        assert!(allows(Some(OsStr::new("on"))));
        assert!(!allows(Some(OsStr::new("off"))));
    }
}
