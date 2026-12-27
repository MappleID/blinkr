//! The launcher window: search box, result list and show/hide.

mod input;
mod selection;
mod view;

use eframe::egui::{self, ViewportCommand};

use crate::{
    focus::FocusWatch,
    hotkey::Hotkey,
    launcher, search,
    types::{AppEntry, AppError},
};
use input::Keys;

const TITLE: &str = "Launcher";
const SIZE: [f32; 2] = [600.0, 400.0];
const MAX_RESULTS: usize = 8;
/// Frames after a show on which focus is requested again if still missing.
const FOCUS_ATTEMPTS: u8 = 3;

/// Opens the launcher window and blocks until the user quits.
pub fn run(apps: Vec<AppEntry>) -> Result<(), AppError> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size(SIZE)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|cc| {
            Ok(Box::new(Launcher::new(
                apps,
                Hotkey::register(&cc.egui_ctx),
            )))
        }),
    )
    .map_err(|error| AppError::Ui(error.to_string()))
}

struct Launcher {
    apps: Vec<AppEntry>,
    /// Without a hotkey the window can never be hidden.
    hotkey: Result<Hotkey, AppError>,
    query: String,
    results: Vec<usize>,
    selected: usize,
    launch_error: Option<AppError>,
    visible: bool,
    just_shown: bool,
    focus_attempts: u8,
    /// Hides the window when the user clicks off it.
    focus_watch: FocusWatch,
}

impl Launcher {
    fn new(apps: Vec<AppEntry>, hotkey: Result<Hotkey, AppError>) -> Self {
        let mut launcher = Self {
            apps,
            hotkey,
            query: String::new(),
            results: Vec::new(),
            selected: 0,
            launch_error: None,
            visible: false,
            just_shown: false,
            focus_attempts: 0,
            focus_watch: FocusWatch::default(),
        };
        launcher.reset();
        launcher
    }

    /// Fresh state for a window that is (about to be) on screen.
    fn reset(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.launch_error = None;
        self.visible = true;
        self.just_shown = true;
        self.focus_attempts = FOCUS_ATTEMPTS;
        self.focus_watch.reset();
        self.refresh();
    }

    fn refresh(&mut self) {
        self.results = search::search(&self.apps, &self.query, MAX_RESULTS);
        self.selected = selection::clamp(self.selected, self.results.len());
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.reset();
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn hide(&mut self, ctx: &egui::Context) {
        if self.hotkey.is_ok() {
            self.visible = false;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    fn ensure_focus(&mut self, ctx: &egui::Context) {
        if self.focus_attempts == 0 {
            return;
        }
        // The focus flag may be stale on the first frame, so ask regardless.
        if !self.just_shown && ctx.input(|i| i.focused) {
            self.focus_attempts = 0;
            return;
        }
        self.focus_attempts -= 1;
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn launch_selected(&mut self, ctx: &egui::Context) {
        let app = self
            .results
            .get(self.selected)
            .and_then(|&index| self.apps.get(index));
        let Some(app) = app else {
            return;
        };
        match launcher::launch(app) {
            Ok(()) => {
                self.launch_error = None;
                self.hide(ctx);
            }
            Err(error) => {
                self.launch_error = Some(error);
                // Windows may have shown its own error dialog, taking focus.
                // Only a loss after focus returns may hide the error.
                self.focus_watch.reset();
                self.focus_attempts = FOCUS_ATTEMPTS;
                ctx.request_repaint();
            }
        }
    }
}

impl eframe::App for Launcher {
    // Still called while the window is hidden, unlike `ui`.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pressed = self.hotkey.as_ref().is_ok_and(Hotkey::take_pressed);
        if pressed {
            if self.visible {
                self.hide(ctx);
            } else {
                self.show(ctx);
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ensure_focus(&ctx);
        // A focus change repaints, so this sees every loss while shown.
        let lost_focus = self.focus_watch.lost(ctx.input(|i| i.focused));
        if std::mem::take(&mut self.just_shown) {
            ctx.input_mut(input::discard_typing);
        }
        let keys = ctx.input_mut(Keys::consume);

        let clicked = egui::CentralPanel::default()
            .show(ui, |ui| self.draw(ui))
            .inner;

        self.selected = selection::step(self.selected, keys.up, keys.down, self.results.len());
        if keys.up > 0 || keys.down > 0 {
            // The highlight was drawn before the move.
            ctx.request_repaint();
        }

        if keys.quit || (keys.escape && self.hotkey.is_err()) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if keys.escape {
            self.hide(&ctx);
        } else if keys.enter || clicked {
            self.launch_selected(&ctx);
        } else if lost_focus {
            self.hide(&ctx);
        }
    }
}
