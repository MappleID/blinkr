//! Which keys can make a shortcut, and how a shortcut is written out.

use egui::Key;
use global_hotkey::hotkey::Code;

use crate::types::HotkeyBinding;

/// The key code to register, or why `binding` cannot be a global shortcut.
pub(crate) fn check(binding: &HotkeyBinding) -> Result<Code, &'static str> {
    let code = code(binding.key).ok_or("that key cannot be used")?;
    if !binding.ctrl && !binding.alt {
        return Err("the shortcut needs Ctrl or Alt");
    }
    let only_ctrl = binding.ctrl && !binding.alt && !binding.shift;
    if only_ctrl && binding.key == Key::Q {
        return Err("Ctrl+Q quits Blinkr");
    }
    if binding.alt && !binding.ctrl && binding.key == Key::F4 {
        return Err("Alt+F4 closes windows");
    }
    Ok(code)
}

/// For example `CTRL+ALT+SPACE`.
pub(crate) fn label(binding: &HotkeyBinding) -> String {
    let mut text = String::new();
    for (held, name) in [
        (binding.ctrl, "CTRL+"),
        (binding.alt, "ALT+"),
        (binding.shift, "SHIFT+"),
    ] {
        if held {
            text.push_str(name);
        }
    }
    text.push_str(&binding.key.name().to_uppercase());
    text
}

/// One egui key per code, so a saved key registers the same way every time.
fn code(key: Key) -> Option<Code> {
    use Code as C;
    use Key as K;
    Some(match key {
        K::A => C::KeyA,
        K::B => C::KeyB,
        K::C => C::KeyC,
        K::D => C::KeyD,
        K::E => C::KeyE,
        K::F => C::KeyF,
        K::G => C::KeyG,
        K::H => C::KeyH,
        K::I => C::KeyI,
        K::J => C::KeyJ,
        K::K => C::KeyK,
        K::L => C::KeyL,
        K::M => C::KeyM,
        K::N => C::KeyN,
        K::O => C::KeyO,
        K::P => C::KeyP,
        K::Q => C::KeyQ,
        K::R => C::KeyR,
        K::S => C::KeyS,
        K::T => C::KeyT,
        K::U => C::KeyU,
        K::V => C::KeyV,
        K::W => C::KeyW,
        K::X => C::KeyX,
        K::Y => C::KeyY,
        K::Z => C::KeyZ,
        K::Num0 => C::Digit0,
        K::Num1 => C::Digit1,
        K::Num2 => C::Digit2,
        K::Num3 => C::Digit3,
        K::Num4 => C::Digit4,
        K::Num5 => C::Digit5,
        K::Num6 => C::Digit6,
        K::Num7 => C::Digit7,
        K::Num8 => C::Digit8,
        K::Num9 => C::Digit9,
        K::F1 => C::F1,
        K::F2 => C::F2,
        K::F3 => C::F3,
        K::F4 => C::F4,
        K::F5 => C::F5,
        K::F6 => C::F6,
        K::F7 => C::F7,
        K::F8 => C::F8,
        K::F9 => C::F9,
        K::F10 => C::F10,
        K::F11 => C::F11,
        K::F12 => C::F12,
        K::F13 => C::F13,
        K::F14 => C::F14,
        K::F15 => C::F15,
        K::F16 => C::F16,
        K::F17 => C::F17,
        K::F18 => C::F18,
        K::F19 => C::F19,
        K::F20 => C::F20,
        K::F21 => C::F21,
        K::F22 => C::F22,
        K::F23 => C::F23,
        K::F24 => C::F24,
        K::Space => C::Space,
        K::Enter => C::Enter,
        K::Tab => C::Tab,
        K::Backspace => C::Backspace,
        K::Delete => C::Delete,
        K::Insert => C::Insert,
        K::Home => C::Home,
        K::End => C::End,
        K::PageUp => C::PageUp,
        K::PageDown => C::PageDown,
        K::ArrowUp => C::ArrowUp,
        K::ArrowDown => C::ArrowDown,
        K::ArrowLeft => C::ArrowLeft,
        K::ArrowRight => C::ArrowRight,
        K::Minus => C::Minus,
        K::Equals => C::Equal,
        K::Comma => C::Comma,
        K::Period => C::Period,
        K::Semicolon => C::Semicolon,
        K::Slash => C::Slash,
        K::Backslash => C::Backslash,
        K::Backtick => C::Backquote,
        K::Quote => C::Quote,
        K::OpenBracket => C::BracketLeft,
        K::CloseBracket => C::BracketRight,
        _ => return None,
    })
}
