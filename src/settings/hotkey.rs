//! The shortcut's `ctrl+alt+Space` form in the settings file.

use egui::Key;

use crate::{hotkey::check, types::HotkeyBinding};

/// `None` if the text is not a shortcut that could be registered.
pub(super) fn parse(value: &str) -> Option<HotkeyBinding> {
    let mut parts = value.split('+').map(str::trim);
    let key = Key::from_name(parts.next_back()?)?;
    let mut binding = HotkeyBinding {
        ctrl: false,
        alt: false,
        shift: false,
        key,
    };
    for part in parts {
        match part {
            "ctrl" => binding.ctrl = true,
            "alt" => binding.alt = true,
            "shift" => binding.shift = true,
            _ => return None,
        }
    }
    check(&binding).ok().map(|_| binding)
}

pub(super) fn serialize(binding: &HotkeyBinding) -> String {
    let mut text = String::new();
    for (held, name) in [
        (binding.ctrl, "ctrl+"),
        (binding.alt, "alt+"),
        (binding.shift, "shift+"),
    ] {
        if held {
            text.push_str(name);
        }
    }
    text.push_str(binding.key.name());
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_usable_key_round_trips() {
        let mut usable = 0;
        for &key in Key::ALL {
            let binding = HotkeyBinding {
                ctrl: true,
                alt: true,
                shift: true,
                key,
            };
            if check(&binding).is_ok() {
                usable += 1;
                assert_eq!(parse(&serialize(&binding)), Some(binding), "{key:?}");
            }
        }
        assert!(usable > 80, "{usable}");
    }

    #[test]
    fn bad_values_are_refused() {
        for bad in [
            "",
            "Space",
            "shift+A",
            "win+A",
            "alt+",
            "alt+Nope",
            "ctrl+Escape",
            "ctrl+Q",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
