//! A hotkey that never touches the system, for tests.

use std::sync::mpsc::{self, Sender};

use global_hotkey::hotkey::{Code, HotKey};

use super::{Backend, Hotkey};
use crate::types::HotkeyBinding;

/// Refuses every shortcut on the key `taken`, as if another program had it.
struct Fake {
    taken: Option<Code>,
}

impl Backend for Fake {
    fn register(&self, hotkey: HotKey) -> Result<(), global_hotkey::Error> {
        if self.taken == Some(hotkey.key) {
            return Err(global_hotkey::Error::AlreadyRegistered(hotkey));
        }
        Ok(())
    }

    fn unregister(&self, _: HotKey) -> Result<(), global_hotkey::Error> {
        Ok(())
    }
}

/// A hotkey started on `binding`, with the sender that presses ids.
pub(crate) fn hotkey(binding: HotkeyBinding, taken: Option<Code>) -> (Hotkey, Sender<u32>) {
    let (sender, presses) = mpsc::channel();
    let mut hotkey = Hotkey::without_backend(presses);
    hotkey.backend = Some(Box::new(Fake { taken }));
    hotkey.rebind(binding);
    (hotkey, sender)
}

/// The id a press of the current shortcut arrives with.
pub(crate) fn active_id(hotkey: &Hotkey) -> Option<u32> {
    hotkey.active.map(|(_, registered)| registered.id())
}
