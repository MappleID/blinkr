//! The window settings, edit layout mode and when blur is asked for.

use egui::{
    Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, ViewportCommand, pos2,
    vec2,
};

use super::{View, harness, harness::Harness};
use crate::{
    types::{AppEntry, Layout, Position},
    window::Frontend,
};

const MOVED: Layout = Layout {
    width: 800,
    height: 500,
    position: Some(Position { x: 10, y: 20 }),
};

/// The editor open on a window that has been dragged elsewhere.
fn editing() -> Harness {
    let mut window = Harness::new();
    window.launcher.open_settings();
    window.launcher.edit_layout();
    window.frame(Vec::new());
    window.frame(Vec::new());
    window.launcher.moved(MOVED);
    window
}

fn saved(window: &Harness) -> Layout {
    window.launcher.prefs.settings.layout
}

#[test]
fn done_keeps_the_new_layout() {
    let mut window = editing();
    assert!(window.launcher.wants().editing);
    assert_eq!(window.launcher.wants().layout, MOVED);
    assert_eq!(saved(&window), Layout::default());
    window.click("Done");
    assert_eq!(saved(&window), MOVED);
    assert!(!window.launcher.wants().editing);
    assert_eq!(window.launcher.view, View::Settings);
}

#[test]
fn cancel_and_escape_restore_the_old_layout() {
    for by_key in [false, true] {
        let mut window = editing();
        if by_key {
            window.key(Key::Escape);
        } else {
            window.click("Cancel");
        }
        assert_eq!(window.launcher.wants().layout, Layout::default());
        assert!(!window.launcher.wants().editing);
        assert_eq!(window.launcher.view, View::Settings);
    }
}

#[test]
fn reset_returns_to_the_default_without_leaving() {
    let mut window = editing();
    window.click("Reset");
    let wants = window.launcher.wants();
    assert_eq!(wants.layout, Layout::default());
    assert!(wants.editing);
}

#[test]
fn moves_outside_editing_are_ignored_and_bad_ones_clamped() {
    let mut window = Harness::new();
    window.launcher.moved(MOVED);
    assert_eq!(window.launcher.wants().layout, Layout::default());
    let mut window = editing();
    window.launcher.moved(Layout {
        width: 1,
        height: u16::MAX,
        position: Some(Position {
            x: -32000,
            y: -32000,
        }),
    });
    let layout = window.launcher.wants().layout;
    assert_eq!((layout.width, layout.height), (480, 900));
    assert_eq!(layout.position, MOVED.position);
}

#[test]
fn losing_focus_and_typing_do_nothing_while_editing() {
    let mut window = editing();
    window.focused = false;
    let commands = window.frame(Vec::new());
    assert!(commands.is_empty(), "{commands:?}");
    window.focused = true;
    window.frame(vec![Event::Text("g".to_owned())]);
    window.key(Key::ArrowDown);
    window.key(Key::Enter);
    assert!(harness::launched().is_empty());
    assert!(window.launcher.query.is_empty());
    assert!(window.launcher.wants().editing);
}

#[test]
fn hiding_cancels_the_edit() {
    let mut window = editing();
    window.hide();
    assert!(!window.launcher.wants().editing);
    assert_eq!(window.launcher.wants().layout, Layout::default());
}

#[test]
fn quitting_does_not_save_the_unconfirmed_layout() {
    let mut window = editing();
    let commands = window.frame(vec![Event::Key {
        key: Key::Q,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    assert!(commands.contains(&ViewportCommand::Close));
    assert_eq!(saved(&window), Layout::default());
}

#[test]
fn only_the_background_drags_and_only_the_grip_resizes() {
    let press = |window: &mut Harness, at| {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        window.frame(vec![Event::PointerMoved(at)]);
        let mut commands = window.frame(vec![button(true)]);
        commands.extend(window.frame(vec![button(false)]));
        commands
    };
    let mut window = editing();
    assert_eq!(
        press(&mut window, pos2(40.0, 200.0)),
        [ViewportCommand::StartDrag]
    );
    let resize = ViewportCommand::BeginResize(egui::ResizeDirection::SouthEast);
    assert_eq!(press(&mut window, pos2(590.0, 390.0)), [resize]);
    let done = window.centre_of("Done");
    assert_eq!(press(&mut window, done), []);
}

#[test]
fn blur_is_wanted_only_while_the_list_scrolls() {
    let mut window = Harness::new();
    window.launcher.apps = (0..60)
        .map(|n| AppEntry {
            name: format!("app {n:02}"),
            path: format!("{n}.lnk").into(),
        })
        .collect();
    window.launcher.refresh();
    let wheel = || {
        vec![
            Event::PointerMoved(pos2(300.0, 260.0)),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                source: MouseWheelSource::Wheel,
                delta: vec2(0.0, -60.0),
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
            },
        ]
    };
    let scroll = |window: &mut Harness| {
        let mut blurred = false;
        window.frame(wheel());
        for _ in 0..10 {
            window.frame(Vec::new());
            blurred |= window.launcher.wants().blur;
        }
        blurred
    };
    let settle = |window: &mut Harness| {
        for _ in 0..30 {
            window.frame(Vec::new());
        }
        window.launcher.wants().blur
    };
    settle(&mut window);
    assert!(!scroll(&mut window), "off by default");
    window.launcher.prefs.settings.motion_blur = true;
    assert!(!settle(&mut window));
    assert!(scroll(&mut window));
    assert!(!settle(&mut window), "still again");
    // Typing swaps the list and jumps to its top, which is not scrolling.
    window.frame(vec![Event::Text("app".to_owned())]);
    assert!(!window.launcher.wants().blur);
    assert!(!settle(&mut window));
}
