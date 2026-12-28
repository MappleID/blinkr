//! Reaching the uninstall button and confirming it.

use egui::{Key, ViewportCommand};

use super::{
    View, harness,
    harness::{Harness, settings},
};

/// Settings at the smallest window height, scrolled to the top.
fn small_settings() -> Harness {
    let mut window = Harness::new();
    window.height = 320.0;
    window.launcher.open_settings();
    window.frame(Vec::new());
    window.frame(Vec::new());
    window
}

/// Settings scrolled down to the uninstall button.
fn at_the_end() -> Harness {
    let mut window = small_settings();
    window.scroll_to_end();
    window
}

/// Draws the frames a scroll needs to show up after it is asked for.
fn settle(window: &mut Harness) {
    window.frame(Vec::new());
    window.frame(Vec::new());
}

fn click(window: &mut Harness, label: &str) {
    window.click(label);
    settle(window);
}

/// Whether the widget is above the footer and below the top of the window.
fn in_view(window: &Harness, label: &str) -> bool {
    let y = window.centre_of(label).y;
    // The footer's last hint: everything from there down is covered.
    y > 0.0 && y < window.centre_of("CTRL+Q quit").y
}

#[test]
fn uninstalling_needs_a_confirmation() {
    let mut window = at_the_end();
    click(&mut window, "Uninstall Blinkr");
    window.key(Key::Escape);
    settle(&mut window);
    assert_eq!(window.launcher.view, View::Settings);
    assert!(!window.launcher.uninstaller.confirming);
    click(&mut window, "Uninstall Blinkr");
    click(&mut window, "Cancel");
    assert!(!window.launcher.uninstaller.confirming);
    assert_eq!(harness::uninstalls(), 0);
    click(&mut window, "Uninstall Blinkr");
    click(&mut window, "Confirm uninstall");
    assert_eq!(harness::uninstalls(), 1);
    assert!(window.launcher.uninstaller.done);
}

#[test]
fn the_confirm_step_is_scrolled_into_view() {
    let mut window = at_the_end();
    click(&mut window, "Uninstall Blinkr");
    assert!(in_view(&window, "Cancel"));
    assert!(in_view(&window, "Confirm uninstall"));
}

#[test]
fn recording_a_shortcut_drops_the_confirmation() {
    let mut window = settings();
    click(&mut window, "Uninstall Blinkr");
    click(&mut window, "Change shortcut");
    assert!(window.launcher.recorder.active);
    assert!(!window.launcher.uninstaller.confirming);
}

#[test]
fn a_double_click_cannot_confirm() {
    for height in [320.0, 900.0] {
        let mut window = small_settings();
        window.height = height;
        window.scroll_to_end();
        let first = window.centre_of("Uninstall Blinkr");
        click(&mut window, "Uninstall Blinkr");
        // The first button is on the right; confirming is at the left edge,
        // so it ends before twice its centre.
        assert!(window.centre_of("Confirm uninstall").x * 3.0 < first.x);
        window.click_at(first);
        assert_eq!(harness::uninstalls(), 0);
    }
}

#[test]
fn confirming_closes_and_a_failure_is_shown_instead() {
    let mut window = settings();
    window.launcher.uninstall(&egui::Context::default());
    assert!(window.launcher.uninstaller.done);
    let commands = window.frame(Vec::new());
    assert!(!commands.contains(&ViewportCommand::Visible(false)));

    let mut window = at_the_end();
    window.launcher.uninstaller.run = || Err(crate::types::AppError::Uninstall("no".to_owned()));
    click(&mut window, "Uninstall Blinkr");
    click(&mut window, "Confirm uninstall");
    assert!(!window.launcher.uninstaller.done);
    assert!(window.launcher.uninstaller.error.is_some());
    assert!(in_view(&window, "Uninstall Blinkr"));
}

#[test]
fn the_button_is_only_reached_by_scrolling_to_the_end() {
    let mut window = small_settings();
    assert!(!in_view(&window, "Uninstall Blinkr"));
    window.scroll_to_end();
    assert!(in_view(&window, "Uninstall Blinkr"));
    let last_setting = window.centre_of("Motion blur: softer, smoother scrolling");
    assert!(window.centre_of("Uninstall Blinkr").y > last_setting.y);
}
