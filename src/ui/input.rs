//! Reads launcher keys and removes them before the text box sees them.

use egui::{Event, InputState, Key, Modifiers};

#[derive(Default)]
pub(super) struct Keys {
    pub(super) quit: bool,
    pub(super) escape: bool,
    pub(super) enter: bool,
    /// Ctrl+Shift+Enter: run as administrator.
    pub(super) admin: bool,
    /// Ctrl+O: open the file location.
    pub(super) location: bool,
    pub(super) tab: bool,
    pub(super) up: usize,
    pub(super) down: usize,
}

impl Keys {
    pub(super) fn consume(input: &mut InputState) -> Self {
        // Held-down Enter or Esc must not act again on every key repeat.
        let escape = first_press(&input.events, Key::Escape);
        let enter = first_press(&input.events, Key::Enter);
        let tab = first_press(&input.events, Key::Tab);
        // A held Ctrl+Q left over from recording a shortcut must not quit.
        let quit = first_press(&input.events, Key::Q);
        input.consume_key(Modifiers::NONE, Key::Tab);
        input.consume_key(Modifiers::NONE, Key::Escape);
        input.consume_key(Modifiers::NONE, Key::Enter);
        // Read from the event itself, as the modifiers may be let go by now.
        let admin = input.events.iter().any(is_admin_enter);
        input.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Enter);
        let location = first_press(&input.events, Key::O);
        Self {
            quit: input.consume_key(Modifiers::COMMAND, Key::Q) && quit,
            escape,
            // One press does one thing.
            enter: enter && !admin,
            admin,
            location: input.consume_key(Modifiers::COMMAND, Key::O) && location,
            tab,
            up: input.count_and_consume_key(Modifiers::NONE, Key::ArrowUp),
            down: input.count_and_consume_key(Modifiers::NONE, Key::ArrowDown),
        }
    }
}

/// Whether the user is typing or editing text, which belongs in the search box.
pub(super) fn starts_typing(events: &[Event]) -> bool {
    events.iter().any(|event| match event {
        Event::Text(text) => !text.is_empty(),
        Event::Paste(_) => true,
        Event::Key { key, pressed, .. } => *pressed && *key == Key::Backspace,
        _ => false,
    })
}

/// Drops keystrokes queued from before the window was shown.
pub(super) fn discard_typing(input: &mut InputState) {
    input.events.retain(|event| !is_typing(event));
}

fn is_typing(event: &Event) -> bool {
    matches!(event, Event::Key { .. } | Event::Text(_) | Event::Ime(_))
}

fn is_admin_enter(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { key: Key::Enter, pressed: true, repeat: false, modifiers, .. }
            if modifiers.command && modifiers.shift
    )
}

fn first_press(events: &[Event], wanted: Key) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            Event::Key { key, pressed: true, repeat: false, .. } if *key == wanted
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(pressed: bool, repeat: bool) -> Event {
        Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn only_a_fresh_press_counts() {
        assert!(first_press(&[enter(true, false)], Key::Enter));
        assert!(!first_press(&[enter(true, true)], Key::Enter));
        assert!(!first_press(&[enter(false, false)], Key::Enter));
        assert!(!first_press(&[enter(true, false)], Key::Escape));
    }

    #[test]
    fn typing_events_are_recognised() {
        assert!(is_typing(&enter(true, false)));
        assert!(is_typing(&Event::Text(" ".to_owned())));
        assert!(!is_typing(&Event::WindowFocused(false)));
    }
}
