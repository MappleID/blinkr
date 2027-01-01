//! Drives the real window headlessly with injected events. Nothing is launched
//! and nothing is written to disk.

mod features;
mod harness;
mod prompts;
mod uninstall;
mod window;

use std::{path::PathBuf, time::Duration};

use egui::{Event, Key, PointerButton};

use super::View;
use crate::types::ListMode;
use harness::Harness;

#[test]
fn clicking_a_row_launches_and_records_it() {
    let mut window = Harness::new();
    window.click("beta");
    assert_eq!(harness::launched(), ["beta"]);
    assert_eq!(window.recents(), [PathBuf::from("beta.lnk")]);
}

#[test]
fn enter_launches_the_selected_row() {
    let mut window = Harness::new();
    window.key(Key::ArrowDown);
    window.key(Key::Enter);
    assert_eq!(harness::launched(), ["beta"]);
    assert_eq!(window.recents(), [PathBuf::from("beta.lnk")]);
}

#[test]
fn the_recents_tab_lists_what_was_launched() {
    let mut window = Harness::new();
    window.click("beta");
    window.click("RECENTS");
    assert_eq!(window.launcher.prefs.settings.list_mode, ListMode::Recents);
    assert_eq!(window.launcher.results, [1]);
    window.click("beta");
    assert_eq!(harness::launched(), ["beta", "beta"]);
}

#[test]
fn clicking_elsewhere_blurs_and_clicking_the_box_focuses() {
    let mut window = Harness::new();
    assert!(window.box_focused());
    window.click_at(window.blank());
    assert!(!window.box_focused());
    window.frame(Vec::new());
    assert!(!window.box_focused());
    window.click("> box");
    assert!(window.box_focused());
}

#[test]
fn only_a_focused_box_on_screen_wakes_the_window_to_blink() {
    let mut window = Harness::new();
    let settle = |window: &mut Harness| {
        for _ in 0..30 {
            window.frame(Vec::new());
        }
        window.repaint_delay
    };
    let half_second = Duration::from_millis(600);
    assert!(settle(&mut window) <= half_second);
    window.click_at(window.blank());
    assert_eq!(settle(&mut window), Duration::MAX);
    window.click("> box");
    window.launcher.open_settings();
    assert_eq!(settle(&mut window), Duration::MAX);
    window.launcher.show_search();
    window.launcher.visible = false;
    assert_eq!(settle(&mut window), Duration::MAX);
}

#[test]
fn typing_while_blurred_keeps_the_first_character() {
    let mut window = Harness::new();
    window.click_at(window.blank());
    window.frame(vec![Event::Text("g".to_owned())]);
    assert!(window.box_focused());
    assert_eq!(window.launcher.query, "g");
}

#[test]
fn keys_work_while_blurred_without_focusing_other_controls() {
    let mut window = Harness::new();
    window.click_at(window.blank());
    window.key(Key::Tab);
    assert_eq!(window.launcher.prefs.settings.list_mode, ListMode::Recents);
    assert!(window.nothing_focused());
    window.key(Key::Tab);
    window.key(Key::ArrowDown);
    assert_eq!(window.launcher.selected, 1);
    assert!(window.nothing_focused());
    window.key(Key::Enter);
    assert_eq!(harness::launched(), ["beta"]);
}

#[test]
fn leaving_settings_focuses_the_box() {
    let mut window = Harness::new();
    window.launcher.open_settings();
    window.frame(Vec::new());
    window.key(Key::Escape);
    window.frame(Vec::new());
    assert_eq!(window.launcher.view, View::Search);
    assert!(window.box_focused());
}

#[test]
fn right_click_hides_an_app_and_restore_all_brings_it_back() {
    let mut window = Harness::new();
    window.press("beta", PointerButton::Secondary);
    window.click("Hide from All Apps");
    assert_eq!(window.launcher.results, [0, 2]);
    assert!(harness::launched().is_empty());
    window.launcher.open_settings();
    // The LIST section is below the fold; a taller window avoids scrolling.
    window.height = 900.0;
    window.frame(Vec::new());
    window.click("Restore all");
    assert!(window.launcher.hidden.paths.is_empty());
    assert_eq!(window.launcher.results, [0, 1, 2]);
}

#[test]
fn escape_closes_the_menu_before_the_window() {
    let mut window = Harness::new();
    window.press("beta", PointerButton::Secondary);
    let commands = window.key(Key::Escape);
    assert!(commands.is_empty(), "{commands:?}");
    window.frame(Vec::new());
    assert!(!window.has("Hide from All Apps"));
}
