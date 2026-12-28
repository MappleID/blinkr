//! Launching the selected app and taking keyboard focus.

use eframe::egui::{self, ViewportCommand};

use super::{FOCUS_ATTEMPTS, Launcher};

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

    pub(super) fn launch_selected(&mut self, ctx: &egui::Context) {
        let app = self
            .results
            .get(self.selected)
            .and_then(|&index| self.apps.get(index));
        let Some(app) = app else {
            return;
        };
        match (self.launch)(app) {
            Ok(()) => {
                self.launch_error = None;
                self.history.record(&app.path);
                self.refresh();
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
