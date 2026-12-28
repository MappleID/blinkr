//! The HOTKEY settings: showing, recording and resetting the shortcut.

use egui::{self, Event, Key, Modifiers};

use super::{Launcher, theme::Palette, widgets};
use crate::{hotkey, types::HotkeyBinding};

/// Whether the next key press is to become the shortcut.
#[derive(Default)]
pub(super) struct Recorder {
    pub(super) active: bool,
    /// Why the last keys pressed were not accepted.
    note: Option<&'static str>,
}

impl Recorder {
    fn start(&mut self) {
        self.active = true;
        self.note = None;
    }

    pub(super) fn stop(&mut self) {
        self.active = false;
        self.note = None;
    }
}

impl Launcher {
    /// Takes all of this frame's keyboard input and records from it.
    pub(super) fn capture_hotkey(&mut self, ctx: &egui::Context) {
        let events = ctx.input_mut(|input| {
            let (keys, rest) = std::mem::take(&mut input.events)
                .into_iter()
                .partition::<Vec<_>, _>(is_keyboard);
            input.events = rest;
            keys
        });
        for event in events {
            if !self.recorder.active {
                break;
            }
            self.record(&event);
        }
    }

    fn record(&mut self, event: &Event) {
        let Event::Key {
            key,
            physical_key,
            pressed,
            repeat,
            modifiers,
        } = *event
        else {
            return;
        };
        if pressed && key == Key::Escape {
            self.recorder.stop();
            return;
        }
        let fresh = pressed && !repeat;
        if !(fresh || !pressed && release_stands_for_press(key, modifiers)) || is_modifier(key) {
            return;
        }
        let mut binding = HotkeyBinding {
            ctrl: modifiers.ctrl,
            alt: modifiers.alt,
            shift: modifiers.shift,
            key,
        };
        // Shift turns `1` into `!`; the key underneath is the one meant.
        if hotkey::check(&binding) == Err("that key cannot be used") {
            binding.key = physical_key.unwrap_or(key);
        }
        match hotkey::check(&binding) {
            Ok(_) => {
                self.recorder.stop();
                self.change_hotkey(binding);
            }
            Err(why) => self.recorder.note = Some(why),
        }
    }

    /// The working shortcut was pressed while recording. Windows keeps those
    /// keys to itself, so this is how it is chosen again.
    pub(super) fn record_current(&mut self) {
        self.recorder.stop();
        if let Some(binding) = self.hotkey.active() {
            self.change_hotkey(binding);
        }
    }

    /// Saved only if it could be registered.
    fn change_hotkey(&mut self, binding: HotkeyBinding) {
        if self.hotkey.rebind(binding) {
            self.prefs.settings.hotkey = binding;
        }
    }

    pub(super) fn draw_hotkey(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        widgets::section(ui, palette, "HOTKEY");
        ui.horizontal_wrapped(|ui| {
            match self.hotkey.active() {
                Some(binding) => {
                    widgets::key_hint(ui, palette, &hotkey::label(&binding), "shows Blinkr");
                }
                None => {
                    ui.colored_label(ui.visuals().error_fg_color, "no shortcut is working");
                }
            }
            if self.recorder.active {
                if widgets::button(ui, palette, "Cancel recording").clicked() {
                    self.recorder.stop();
                }
            } else {
                if widgets::button(ui, palette, "Change shortcut").clicked() {
                    self.recorder.start();
                    ui.ctx().request_repaint();
                }
                if widgets::button(ui, palette, "Reset shortcut").clicked() {
                    self.change_hotkey(HotkeyBinding::default());
                }
            }
        });
        if self.recorder.active {
            ui.colored_label(
                palette.accent,
                "Press the new shortcut, with Ctrl or Alt. Esc cancels.",
            );
            if let Some(note) = self.recorder.note {
                ui.colored_label(ui.visuals().warn_fg_color, note);
            }
        }
        // Repeated here: the top of the page may be scrolled out of sight.
        if let Some(error) = self.hotkey.error() {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
    }
}

fn is_keyboard(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { .. }
            | Event::Text(_)
            | Event::Ime(_)
            | Event::Copy
            | Event::Cut
            | Event::Paste(_)
            | Event::PasteImage(_)
    )
}

/// egui reports the press of a clipboard shortcut as a copy or paste, not as a
/// key, so for those keys only the release tells which one it was.
fn release_stands_for_press(key: Key, modifiers: Modifiers) -> bool {
    let clipboard = matches!(key, Key::C | Key::X | Key::V | Key::Insert | Key::Delete);
    clipboard && (modifiers.ctrl || modifiers.alt)
}

fn is_modifier(key: Key) -> bool {
    let name = key.name();
    ["Shift", "Control", "Alt", "Super"]
        .iter()
        .any(|modifier| name.starts_with(modifier))
}
