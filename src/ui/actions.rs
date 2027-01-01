//! Acting on the selected row and taking keyboard focus.

use egui::{self, ViewportCommand};

use super::{FOCUS_ATTEMPTS, Launcher};
use crate::types::{AppEntry, AppError};

impl Launcher {
    pub(super) fn ensure_focus(&mut self, ctx: &egui::Context) {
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

    pub(super) fn selected_app(&self) -> Option<&AppEntry> {
        self.results
            .get(self.selected)
            .and_then(|&index| self.apps.get(index))
    }

    /// Enter or a click: copies the answer to a sum, otherwise opens the app.
    pub(super) fn launch_selected(&mut self, ctx: &egui::Context) {
        if let Some(answer) = &self.answer {
            ctx.copy_text(answer.clone());
            self.hide(ctx);
            return;
        }
        let Some(app) = self.selected_app().cloned() else {
            return;
        };
        match (self.launch)(&app) {
            Ok(()) => self.opened(ctx, &app),
            Err(error) => self.stay_open(ctx, Some(error)),
        }
    }

    pub(super) fn run_selected_as_admin(&mut self, ctx: &egui::Context) {
        let Some(app) = self.selected_app().cloned() else {
            return;
        };
        match (self.run_as_admin)(&app) {
            Ok(true) => self.opened(ctx, &app),
            // The prompt was declined, which needs no message.
            Ok(false) => self.stay_open(ctx, None),
            Err(error) => self.stay_open(ctx, Some(error)),
        }
    }

    pub(super) fn open_selected_location(&mut self, ctx: &egui::Context) {
        let Some(app) = self.selected_app() else {
            return;
        };
        match (self.open_location)(app) {
            Ok(()) => {
                self.launch_error = None;
                self.hide(ctx);
            }
            Err(error) => self.stay_open(ctx, Some(error)),
        }
    }

    fn opened(&mut self, ctx: &egui::Context, app: &AppEntry) {
        self.launch_error = None;
        self.history.record(&app.path);
        self.refresh();
        self.hide(ctx);
    }

    /// Nothing was started, so the window stays and takes the keyboard back.
    fn stay_open(&mut self, ctx: &egui::Context, error: Option<AppError>) {
        self.launch_error = error;
        // Windows may have shown its own dialog, taking focus. Only a loss
        // after focus returns may hide the window.
        self.focus_watch.reset();
        self.focus_attempts = FOCUS_ATTEMPTS;
        ctx.request_repaint();
    }
}
