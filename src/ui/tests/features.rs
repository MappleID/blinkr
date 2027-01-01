//! Rescanning, the calculator and the extra ways to open an app.

use egui::{Context, Key, Modifiers};

use super::{harness, harness::Harness};
use crate::types::{AppEntry, AppError};

const ADMIN: Modifiers = Modifiers::COMMAND.plus(Modifiers::SHIFT);

fn installed(names: &[&str]) -> Result<Vec<AppEntry>, AppError> {
    Ok(names
        .iter()
        .map(|name| AppEntry {
            name: (*name).to_owned(),
            path: format!("{name}.lnk").into(),
        })
        .collect())
}

fn names(window: &Harness) -> Vec<&str> {
    let launcher = &window.launcher;
    launcher
        .results
        .iter()
        .filter_map(|&index| launcher.apps.get(index))
        .map(|app| app.name.as_str())
        .collect()
}

#[test]
fn a_rescan_brings_new_apps_and_keeps_the_selected_and_hidden_ones() {
    let mut window = Harness::new();
    window.launcher.hidden.hide("gamma.lnk".into());
    window.launcher.refresh();
    window.key(Key::ArrowDown);
    window.launcher.rescan.scan = || installed(&["added", "alpha", "beta", "gamma"]);
    window.launcher.rescan.start(&Context::default());
    window.finish_rescan();
    assert_eq!(names(&window), ["added", "alpha", "beta"]);
    assert_eq!(window.launcher.selected, 2);
    assert_eq!(window.launcher.hidden.paths.len(), 1);
}

#[test]
fn a_rescan_leaves_the_first_row_selected_and_clamps_a_removed_one() {
    let mut window = Harness::new();
    window.launcher.rescan.scan = || installed(&["added", "alpha", "beta", "gamma"]);
    window.launcher.rescan.start(&Context::default());
    window.finish_rescan();
    assert_eq!(window.launcher.selected, 0);
    window.launcher.selected = 3;
    window.launcher.rescan.scan = || installed(&["alpha"]);
    window.launcher.rescan.start(&Context::default());
    window.finish_rescan();
    assert_eq!(window.launcher.selected, 0);
    assert_eq!(names(&window), ["alpha"]);
}

#[test]
fn opening_the_program_again_rescans_and_keeps_what_is_typed_when_shown() {
    let mut window = Harness::new();
    let ctx = Context::default();
    window.launcher.query = "al".to_owned();
    window.launcher.bring_up(&ctx);
    assert!(window.launcher.rescan.running());
    assert_eq!(window.launcher.query, "al");
    window.launcher.visible = false;
    window.launcher.bring_up(&ctx);
    assert!(window.launcher.visible && window.launcher.rescan.running());
    assert!(window.launcher.query.is_empty());
}

#[test]
fn a_removed_or_pushed_out_selection_goes_to_the_first_row() {
    let mut window = Harness::new();
    window.key(Key::ArrowDown);
    window.launcher.rescan.scan = || installed(&["alpha", "delta", "gamma"]);
    window.launcher.rescan.start(&Context::default());
    window.finish_rescan();
    assert_eq!(window.launcher.selected, 0);

    window.frame(vec![egui::Event::Text("a".to_owned())]);
    window.key(Key::ArrowDown);
    let chosen = names(&window)[1].to_owned();
    // Eight closer matches push every other one past the limit.
    window.launcher.rescan.scan = || {
        installed(&[
            "a", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "alpha", "delta", "gamma",
        ])
    };
    window.launcher.rescan.start(&Context::default());
    window.finish_rescan();
    assert!(!names(&window).contains(&chosen.as_str()), "{chosen}");
    assert_eq!(window.launcher.selected, 0);
}

#[test]
fn enter_as_a_new_list_arrives_opens_what_was_on_screen() {
    let mut window = Harness::new();
    window.launcher.rescan.scan = || installed(&["added", "alpha", "beta", "gamma"]);
    window.launcher.rescan.start(&Context::default());
    window.wait_for_scan_thread();
    window.key(Key::Enter);
    assert_eq!(harness::launched(), ["alpha"]);
    window.finish_rescan();
    assert_eq!(window.launcher.apps.len(), 4);
}

#[test]
fn a_sum_shows_its_answer_and_enter_copies_it() {
    let mut window = Harness::new();
    window.frame(vec![egui::Event::Text("6*7".to_owned())]);
    window.frame(Vec::new());
    assert!(window.has("= 42"));
    assert!(window.launcher.results.is_empty());
    window.key(Key::Enter);
    assert_eq!(window.copied, ["42"]);
    assert!(harness::launched().is_empty());
    assert!(window.recents().is_empty());
}

#[test]
fn clicking_the_answer_copies_it_too() {
    let mut window = Harness::new();
    window.frame(vec![egui::Event::Text("1+1".to_owned())]);
    window.frame(Vec::new());
    window.click("= 2");
    assert_eq!(window.copied, ["2"]);
}

#[test]
fn ctrl_shift_enter_runs_as_administrator_and_only_that() {
    let mut window = Harness::new();
    window.key(Key::ArrowDown);
    window.chord(Key::Enter, ADMIN);
    assert_eq!(harness::launched(), ["admin beta"]);
    assert_eq!(window.recents().len(), 1);
}

#[test]
fn a_declined_prompt_records_nothing_and_shows_no_error() {
    let mut window = Harness::new();
    harness::accept_elevation(false);
    window.chord(Key::Enter, ADMIN);
    assert_eq!(harness::launched(), ["admin alpha"]);
    assert!(window.recents().is_empty());
    assert!(window.launcher.launch_error.is_none() && window.launcher.visible);
}

#[test]
fn ctrl_o_opens_the_location_without_launching() {
    let mut window = Harness::new();
    window.chord(Key::O, Modifiers::COMMAND);
    assert_eq!(harness::launched(), ["location alpha"]);
    assert!(window.recents().is_empty());
    assert!(window.launcher.query.is_empty());
}
