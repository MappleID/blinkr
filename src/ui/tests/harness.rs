//! A launcher run frame by frame, with widgets found by their labels.

use std::{cell::RefCell, path::PathBuf, time::Duration};

use egui::{
    self, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, ViewportCommand,
    ViewportId, pos2, vec2,
};

use crate::{
    types::{AppEntry, AppError, Settings},
    ui::{
        Launcher, SEARCH_ID, SIZE, hidden_apps::HiddenApps, history::History,
        preferences::Preferences,
    },
};

thread_local! {
    static LAUNCHED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Names of the apps the launcher asked to open on this test's thread.
pub(super) fn launched() -> Vec<String> {
    LAUNCHED.with_borrow(Vec::clone)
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
            Err(AppError::Hotkey("test".to_owned())),
            Preferences::in_memory(Settings::default()),
            history,
            HiddenApps::with(Vec::new(), |_| Ok(())),
        );
        launcher.launch = |app| {
            LAUNCHED.with_borrow_mut(|names| names.push(app.name.clone()));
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
        let mut output = self.ctx.run_ui(input, |ui| launcher.frame(ui));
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

    pub(super) fn key(&mut self, key: Key) -> Vec<ViewportCommand> {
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

    /// What Alt+Space does to a shown window.
    pub(super) fn hide(&mut self) {
        self.launcher.hide(&self.ctx);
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

    /// `"> box"` stands for the prompt sign, which is beside the text box.
    pub(super) fn click(&mut self, label: &str) {
        self.press(label, PointerButton::Primary);
    }

    pub(super) fn press(&mut self, label: &str, button: PointerButton) {
        let wanted = if label == "> box" { ">" } else { label };
        self.pointer(self.centre_of(wanted), button);
    }

    pub(super) fn click_at(&mut self, at: Pos2) {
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
