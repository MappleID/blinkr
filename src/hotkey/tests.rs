use egui::Key;
use global_hotkey::hotkey::Code;

use super::{fake, *};

fn ctrl(key: Key) -> HotkeyBinding {
    HotkeyBinding {
        ctrl: true,
        alt: false,
        shift: false,
        key,
    }
}

#[test]
fn a_taken_shortcut_keeps_the_old_one_working() {
    let start = HotkeyBinding::default();
    let (mut hotkey, presses) = fake::hotkey(start, Some(Code::KeyK));
    assert!(!hotkey.rebind(ctrl(Key::K)));
    assert_eq!(hotkey.active(), Some(start));
    let message = hotkey.error().unwrap().to_string();
    assert!(message.contains("CTRL+K"), "{message}");
    assert!(message.contains("ALT+SPACE still works"), "{message}");
    presses.send(fake::active_id(&hotkey).unwrap()).unwrap();
    assert!(hotkey.take_pressed());
}

#[test]
fn rebinding_clears_the_error_and_ignores_the_old_id() {
    let (mut hotkey, presses) = fake::hotkey(HotkeyBinding::default(), Some(Code::KeyK));
    let old = fake::active_id(&hotkey).unwrap();
    assert!(!hotkey.rebind(ctrl(Key::K)));
    assert!(hotkey.rebind(ctrl(Key::J)));
    assert!(hotkey.error().is_none());
    presses.send(old).unwrap();
    assert!(!hotkey.take_pressed());
    presses.send(fake::active_id(&hotkey).unwrap()).unwrap();
    assert!(hotkey.take_pressed());
    assert!(!hotkey.take_pressed());
}

#[test]
fn a_failure_at_startup_names_the_combo_and_allows_another() {
    let (mut hotkey, _presses) = fake::hotkey(ctrl(Key::K), Some(Code::KeyK));
    assert_eq!(hotkey.active(), None);
    let message = hotkey.error().unwrap().to_string();
    assert!(message.contains("could not register CTRL+K"), "{message}");
    assert!(!message.contains("still works"), "{message}");
    assert!(hotkey.rebind(HotkeyBinding::default()));
    assert!(hotkey.error().is_none());
}

#[test]
fn modifiers_are_required_and_reserved_combos_refused() {
    let shift_only = HotkeyBinding {
        ctrl: false,
        alt: false,
        shift: true,
        key: Key::A,
    };
    assert!(check(&shift_only).is_err());
    assert!(check(&ctrl(Key::Q)).is_err());
    assert!(check(&ctrl(Key::Escape)).is_err());
    assert!(check(&ctrl(Key::A)).is_ok());
    assert_eq!(label(&HotkeyBinding::default()), "ALT+SPACE");
}
