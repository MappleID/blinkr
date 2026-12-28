//! The global shortcut that wakes the UI, which can be changed while running.

use std::sync::mpsc::{self, Receiver};

use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{HotKey, Modifiers},
};

use crate::types::{AppError, HotkeyBinding};
pub(crate) use keys::{check, label};

#[cfg(test)]
pub(crate) mod fake;
mod keys;
#[cfg(test)]
mod tests;

/// What registers shortcuts with the system; faked by tests.
trait Backend {
    fn register(&self, hotkey: HotKey) -> Result<(), global_hotkey::Error>;
    fn unregister(&self, hotkey: HotKey) -> Result<(), global_hotkey::Error>;
}

impl Backend for GlobalHotKeyManager {
    fn register(&self, hotkey: HotKey) -> Result<(), global_hotkey::Error> {
        GlobalHotKeyManager::register(self, hotkey)
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), global_hotkey::Error> {
        GlobalHotKeyManager::unregister(self, hotkey)
    }
}

/// The current registration, if any; dropping it releases the hotkey.
pub struct Hotkey {
    /// `None` if the system's hotkey support could not be started.
    backend: Option<Box<dyn Backend>>,
    active: Option<(HotkeyBinding, HotKey)>,
    /// Why the last change, or the registration at startup, failed.
    error: Option<AppError>,
    /// Ids of the hotkeys pressed.
    presses: Receiver<u32>,
}

impl Hotkey {
    /// Registers `binding`. Must be called on the UI (event loop) thread, at
    /// most once per process because the event handler is set-once. A failure
    /// is kept in `error`, and `rebind` can be used to try another.
    pub fn register(ctx: &egui::Context, binding: HotkeyBinding) -> Self {
        let (sender, presses) = mpsc::channel();
        let ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                if sender.send(event.id).is_err() {
                    eprintln!("hotkey press dropped: the window is shutting down");
                }
                ctx.request_repaint();
            }
        }));
        let mut hotkey = Self::without_backend(presses);
        match GlobalHotKeyManager::new() {
            Ok(manager) => {
                hotkey.backend = Some(Box::new(manager));
                hotkey.rebind(binding);
            }
            Err(error) => hotkey.error = Some(failed(binding, error)),
        }
        hotkey
    }

    fn without_backend(presses: Receiver<u32>) -> Self {
        Self {
            backend: None,
            active: None,
            error: None,
            presses,
        }
    }

    /// Switches to `binding`. On failure the previous shortcut keeps working,
    /// `error` says why, and false is returned.
    pub fn rebind(&mut self, binding: HotkeyBinding) -> bool {
        match self.switch(binding) {
            Ok(leftover) => {
                self.error = leftover;
                true
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }

    /// The new one is registered before the old one is let go. Success may
    /// still carry a complaint about releasing the old one.
    fn switch(&mut self, binding: HotkeyBinding) -> Result<Option<AppError>, AppError> {
        if self.active() == Some(binding) {
            return Ok(None);
        }
        let kept = self.active().map(|old| label(&old));
        let report = |reason: String| {
            let still = kept
                .as_ref()
                .map_or(String::new(), |old| format!("; {old} still works"));
            AppError::Hotkey(format!(
                "could not register {}: {reason}{still}",
                label(&binding)
            ))
        };
        let code = check(&binding).map_err(|why| report(why.to_owned()))?;
        let Some(backend) = &self.backend else {
            return Err(report("global shortcuts are unavailable".to_owned()));
        };
        let mut modifiers = Modifiers::empty();
        modifiers.set(Modifiers::CONTROL, binding.ctrl);
        modifiers.set(Modifiers::ALT, binding.alt);
        modifiers.set(Modifiers::SHIFT, binding.shift);
        let hotkey = HotKey::new(Some(modifiers), code);
        backend.register(hotkey).map_err(|error| {
            report(match error {
                global_hotkey::Error::AlreadyRegistered(_) => {
                    "another program is using it".to_owned()
                }
                other => other.to_string(),
            })
        })?;
        let old = self.active.replace((binding, hotkey));
        Ok(old.and_then(|(old, hotkey)| {
            let error = backend.unregister(hotkey).err()?;
            Some(AppError::Hotkey(format!(
                "could not release {}: {error}",
                label(&old)
            )))
        }))
    }

    /// The shortcut that currently works.
    pub fn active(&self) -> Option<HotkeyBinding> {
        self.active.map(|(binding, _)| binding)
    }

    pub fn error(&self) -> Option<&AppError> {
        self.error.as_ref()
    }

    /// Drains pending presses; true if any was of the current shortcut.
    pub fn take_pressed(&self) -> bool {
        let current = self.active.map(|(_, hotkey)| hotkey.id());
        self.presses
            .try_iter()
            .filter(|&id| Some(id) == current)
            .count()
            > 0
    }
}

fn failed(binding: HotkeyBinding, error: impl std::fmt::Display) -> AppError {
    AppError::Hotkey(format!("could not register {}: {error}", label(&binding)))
}
