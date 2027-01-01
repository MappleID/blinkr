//! A launcher run frame by frame, with widgets found by their labels.

use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    time::Duration,
};

use egui::{self, Event, Id, Pos2, RawInput, Rect, ViewportCommand, ViewportId, pos2, vec2};
use global_hotkey::hotkey::Code;

mod input;

use crate::{
    hotkey::fake,
    types::{AppEntry, Settings},
    ui::{
        Launcher, SEARCH_ID, SIZE, hidden_apps::HiddenApps, history::History,
        preferences::Preferences,
    },
    window::Frontend,
};

thread_local! {
    static UNINSTALLS: Cell<usize> = const { Cell::new(0) };
    static ELEVATE: Cell<bool> = const { Cell::new(true) };
    static LAUNCHED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Names of the apps the launcher asked to open on this test's thread.
pub(super) fn launched() -> Vec<String> {
    LAUNCHED.with_borrow(Vec::clone)
}

/// What the fake administrator prompt answers on this test's thread.
pub(super) fn accept_elevation(accept: bool) {
    ELEVATE.set(accept);
}

/// How often the launcher asked to be uninstalled on this test's thread.
pub(super) fn uninstalls() -> usize {
    UNINSTALLS.get()
}

/// The settings page in a window tall enough to show the hotkey section.
pub(super) fn settings() -> Harness {
    let mut window = Harness::new();
    window.height = 900.0;
    window.launcher.open_settings();
    window.frame(Vec::new());
    window.frame(Vec::new());
    window
}

pub(super) struct Harness {
    pub(super) launcher: Launcher,
    ctx: egui::Context,
    time: f64,
    pub(super) height: f32,
    pub(super) focused: bool,
    /// When the last frame asked to be drawn again.
    pub(super) repaint_delay: Duration,
    /// Labels and rectangles of the last frame's widgets.
    widgets: Vec<(String, Rect)>,
    /// Text the launcher asked to put on the clipboard, which is left alone.
    pub(super) copied: Vec<String>,
}

impl Harness {
    pub(super) fn new() -> Self {
        let apps = ["alpha", "beta", "gamma"].map(|name| AppEntry {
            name: name.to_owned(),
            path: format!("{name}.lnk").into(),
        });
        let history = History::with(Vec::new(), |paths, path| {
            paths.retain(|recent| recent != path);
            paths.insert(0, path.to_path_buf());
            Ok(())
        });
        let mut launcher = Launcher::new(
            apps.into(),
            // Refused, as if in use, so the window starts without a hotkey.
            fake::hotkey(Default::default(), Some(Code::Space)).0,
            Preferences::in_memory(Settings::default()),
            history,
            HiddenApps::with(Vec::new(), |_| Ok(())),
        );
        launcher.launch = |app| {
            LAUNCHED.with_borrow_mut(|names| names.push(app.name.clone()));
            Ok(())
        };
        // Recorded with what was asked, and nothing is started or elevated.
        launcher.run_as_admin = |app| {
            LAUNCHED.with_borrow_mut(|names| names.push(format!("admin {}", app.name)));
            Ok(ELEVATE.get())
        };
        launcher.open_location = |app| {
            LAUNCHED.with_borrow_mut(|names| names.push(format!("location {}", app.name)));
            Ok(())
        };
        launcher.rescan.scan = || Ok(Vec::new());
        // Never the real thing.
        launcher.uninstaller.run = || {
            UNINSTALLS.set(UNINSTALLS.get() + 1);
            Ok(())
        };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut harness = Self {
            launcher,
            ctx,
            time: 0.0,
            height: SIZE[1],
            focused: true,
            repaint_delay: Duration::MAX,
            widgets: Vec::new(),
            copied: Vec::new(),
        };
        // The first frames lay the window out.
        harness.frame(Vec::new());
        harness.frame(Vec::new());
        harness
    }

    /// Runs one frame and returns the window commands it sent.
    pub(super) fn frame(&mut self, events: Vec<Event>) -> Vec<ViewportCommand> {
        self.time += 0.05;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SIZE[0], self.height))),
            time: Some(self.time),
            focused: self.focused,
            events,
            ..RawInput::default()
        };
        let launcher = &mut self.launcher;
        // One pass as the window runs it.
        let mut output = self.ctx.run_ui(input, |ui| {
            launcher.logic(ui.ctx());
            launcher.frame(ui);
        });
        if let Some(update) = output.platform_output.accesskit_update.take() {
            self.widgets = update
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    let b = node.bounds()?;
                    let rect = Rect::from_min_max(
                        pos2(b.x0 as f32, b.y0 as f32),
                        pos2(b.x1 as f32, b.y1 as f32),
                    );
                    let label = node.label().or_else(|| node.value())?;
                    Some((label.to_owned(), rect))
                })
                .collect();
        }
        for command in &output.platform_output.commands {
            if let egui::OutputCommand::CopyText(text) = command {
                self.copied.push(text.clone());
            }
        }
        self.repaint_delay = output
            .viewport_output
            .get(&ViewportId::ROOT)
            .map_or(Duration::MAX, |viewport| viewport.repaint_delay);
        let commands = output
            .viewport_output
            .get(&ViewportId::ROOT)
            .map(|viewport| viewport.commands.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|command| {
                matches!(
                    command,
                    ViewportCommand::Close
                        | ViewportCommand::Visible(_)
                        | ViewportCommand::StartDrag
                        | ViewportCommand::BeginResize(_)
                )
            })
            .collect();
        output.drop_without_applying_deltas();
        commands
    }

    pub(super) fn centre_of(&self, label: &str) -> Pos2 {
        self.widgets
            .iter()
            .find(|(found, _)| found == label)
            .map(|(_, rect)| rect.center())
            .unwrap_or_else(|| panic!("no {label} in {:?}", self.widgets))
    }

    pub(super) fn has(&self, label: &str) -> bool {
        self.widgets.iter().any(|(found, _)| found == label)
    }

    /// Empty space below the three rows.
    pub(super) fn blank(&self) -> Pos2 {
        pos2(SIZE[0] / 2.0, SIZE[1] * 0.65)
    }

    pub(super) fn box_focused(&self) -> bool {
        self.ctx
            .memory(|memory| memory.has_focus(Id::unique(SEARCH_ID)))
    }

    pub(super) fn nothing_focused(&self) -> bool {
        self.ctx.memory(|memory| memory.focused().is_none())
    }

    pub(super) fn recents(&self) -> Vec<PathBuf> {
        self.launcher.history.paths.clone()
    }
}
