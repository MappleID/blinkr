//! Recording a shortcut.

use egui::{Event, Key, Modifiers};
use global_hotkey::hotkey::Code;

use super::{
    View, harness,
    harness::{Harness, settings},
};
use crate::{hotkey::fake, types::HotkeyBinding, window::Frontend};

const CTRL_ALT: Modifiers = Modifiers {
    alt: true,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};

fn binding(key: Key) -> HotkeyBinding {
    HotkeyBinding {
        ctrl: true,
        alt: true,
        shift: false,
        key,
    }
}

fn press(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

fn recording() -> Harness {
    let mut window = settings();
    window.click("Change shortcut");
    assert!(window.launcher.recorder.active);
    window
}

#[test]
fn a_recorded_combo_is_registered_and_kept() {
    let mut window = recording();
    // Unlike the harness's own, this one accepts the default.
    window.launcher.hotkey = fake::hotkey(binding(Key::A), None).0;
    window.frame(vec![press(Key::J, CTRL_ALT, true)]);
    assert!(!window.launcher.recorder.active);
    assert_eq!(window.launcher.hotkey.active(), Some(binding(Key::J)));
    assert_eq!(window.launcher.prefs.settings.hotkey, binding(Key::J));
    window.click("Reset shortcut");
    assert_eq!(
        window.launcher.prefs.settings.hotkey,
        HotkeyBinding::default()
    );
}

#[test]
fn a_clipboard_combo_is_recorded_from_its_release() {
    let mut window = recording();
    window.frame(vec![Event::Copy]);
    window.frame(vec![press(Key::C, CTRL_ALT, false)]);
    assert_eq!(window.launcher.prefs.settings.hotkey, binding(Key::C));
}

#[test]
fn keys_do_nothing_else_while_recording() {
    let mut window = recording();
    let quit = window.frame(vec![press(Key::Q, Modifiers::COMMAND, true)]);
    assert!(quit.is_empty(), "{quit:?}");
    window.frame(vec![press(Key::Enter, Modifiers::NONE, true)]);
    assert!(window.launcher.recorder.active);
    assert_eq!(window.launcher.view, View::Settings);
    window.key(Key::Escape);
    assert!(!window.launcher.recorder.active);
    assert_eq!(window.launcher.view, View::Settings);
    assert!(harness::launched().is_empty());
}

#[test]
fn a_refused_combo_keeps_the_old_one() {
    let mut window = settings();
    let start = HotkeyBinding::default();
    window.launcher.hotkey = fake::hotkey(start, Some(Code::KeyK)).0;
    window.frame(Vec::new());
    window.click("Change shortcut");
    window.frame(vec![press(Key::K, CTRL_ALT, true)]);
    assert_eq!(window.launcher.hotkey.active(), Some(start));
    assert_eq!(window.launcher.prefs.settings.hotkey, start);
    assert!(window.launcher.hotkey.error().is_some());
}

#[test]
fn pressing_the_current_hotkey_while_recording_does_not_hide() {
    let mut window = recording();
    let (hotkey, presses) = fake::hotkey(HotkeyBinding::default(), None);
    presses.send(fake::active_id(&hotkey).unwrap()).unwrap();
    window.launcher.hotkey = hotkey;
    window.launcher.logic(&egui::Context::default());
    assert!(window.launcher.visible);
    assert!(!window.launcher.recorder.active);
}
