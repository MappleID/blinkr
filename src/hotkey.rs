//! Global Alt+Space registration that wakes the UI.

use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};

use crate::types::AppError;

/// A live Alt+Space registration; dropping it releases the hotkey.
pub struct Hotkey {
    // Held only to keep the registration alive.
    _manager: GlobalHotKeyManager,
    presses: Receiver<()>,
}

impl Hotkey {
    /// Registers Alt+Space. Must be called on the UI (event loop) thread,
    /// at most once per process because the event handler is set-once.
    pub fn register(ctx: &egui::Context) -> Result<Self, AppError> {
        let manager = GlobalHotKeyManager::new().map_err(hotkey_error)?;
        let hotkey = HotKey::new(Some(Modifiers::ALT), Code::Space);
        manager.register(hotkey).map_err(hotkey_error)?;

        let (sender, presses) = mpsc::channel();
        let id = hotkey.id();
        let ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event| {
            if is_press(event, id) {
                if sender.send(()).is_err() {
                    eprintln!("hotkey press dropped: the window is shutting down");
                }
                ctx.request_repaint();
            }
        }));

        Ok(Self {
            _manager: manager,
            presses,
        })
    }

    /// Drains pending presses; true if there was at least one.
    pub fn take_pressed(&self) -> bool {
        self.presses.try_iter().count() > 0
    }
}

fn hotkey_error(error: global_hotkey::Error) -> AppError {
    AppError::Hotkey(format!("could not register Alt+Space: {error}"))
}

fn is_press(event: GlobalHotKeyEvent, id: u32) -> bool {
    event.id == id && event.state == HotKeyState::Pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_press_of_our_hotkey_counts() {
        let event = |id, state| GlobalHotKeyEvent { id, state };
        assert!(is_press(event(7, HotKeyState::Pressed), 7));
        assert!(!is_press(event(7, HotKeyState::Released), 7));
        assert!(!is_press(event(8, HotKeyState::Pressed), 7));
    }
}
