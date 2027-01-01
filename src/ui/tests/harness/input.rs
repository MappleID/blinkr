//! What a test does to the window: keys, clicks and the wheel.

use std::{
    thread,
    time::{Duration, Instant},
};

use egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, TouchPhase,
    ViewportCommand, pos2, vec2,
};

use super::Harness;
use crate::ui::SIZE;

impl Harness {
    pub(in crate::ui::tests) fn key(&mut self, key: Key) -> Vec<ViewportCommand> {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut commands = self.frame(vec![event(true)]);
        commands.extend(self.frame(vec![event(false)]));
        commands
    }

    /// A key pressed with modifiers held.
    pub(in crate::ui::tests) fn chord(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    /// Lets a scan send its result without running a pass to take it in.
    pub(in crate::ui::tests) fn wait_for_scan_thread(&self) {
        thread::sleep(Duration::from_millis(500));
    }

    /// Runs passes until the background scan has been taken in.
    pub(in crate::ui::tests) fn finish_rescan(&mut self) {
        let end = Instant::now() + Duration::from_secs(30);
        while self.launcher.rescan.running() && Instant::now() < end {
            self.frame(Vec::new());
            thread::yield_now();
        }
        self.frame(Vec::new());
    }

    /// What Alt+Space does to a shown window.
    pub(in crate::ui::tests) fn hide(&mut self) {
        self.launcher.hide(&self.ctx);
    }

    /// Turns the wheel over the middle of the window until the page ends.
    pub(in crate::ui::tests) fn scroll_to_end(&mut self) {
        let middle = pos2(SIZE[0] / 2.0, self.height / 2.0);
        self.frame(vec![
            Event::PointerMoved(middle),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, -10_000.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            },
        ]);
        // The scroll is smoothed over several frames.
        for _ in 0..60 {
            self.frame(Vec::new());
        }
    }

    /// `"> box"` stands for the prompt sign, which is beside the text box.
    pub(in crate::ui::tests) fn click(&mut self, label: &str) {
        self.press(label, PointerButton::Primary);
    }

    pub(in crate::ui::tests) fn press(&mut self, label: &str, button: PointerButton) {
        let wanted = if label == "> box" { ">" } else { label };
        self.pointer(self.centre_of(wanted), button);
    }

    pub(in crate::ui::tests) fn click_at(&mut self, at: Pos2) {
        self.pointer(at, PointerButton::Primary);
    }

    fn pointer(&mut self, pos: Pos2, button: PointerButton) {
        let event = |pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![event(true)]);
        self.frame(vec![event(false)]);
        self.frame(Vec::new());
    }
}
