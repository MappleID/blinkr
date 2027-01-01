//! Showing and hiding the window, and which page it comes up on.

use egui::{self, ViewportCommand};

use super::{FOCUS_ATTEMPTS, Launcher, View};

impl Launcher {
    /// Fresh state for a window that is (about to be) on screen.
    pub(super) fn reset(&mut self) {
        self.show_search();
        self.query.clear();
        self.select_first();
        self.launch_error = None;
        self.visible = true;
        self.hide_on_first_frame = false;
        self.just_shown = true;
        self.focus_attempts = FOCUS_ATTEMPTS;
        self.focus_watch.reset();
        self.refresh();
    }

    /// Waits for Alt+Space before appearing. Stays visible without a hotkey,
    /// since nothing could bring the window back.
    pub(super) fn start_hidden(&mut self) {
        if self.hotkey.active().is_some() {
            self.visible = false;
            self.hide_on_first_frame = true;
        }
    }

    pub(super) fn show(&mut self, ctx: &egui::Context) {
        self.reset();
        // A menu left open when the window hid must not come back with it.
        egui::Popup::close_all(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
        self.rescan.start(ctx);
    }

    /// Opening the program again: shows a hidden window, and brings a shown one
    /// forward, leaving what is typed in it.
    pub(super) fn bring_up(&mut self, ctx: &egui::Context) {
        if !self.visible {
            self.show(ctx);
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
        // Without a hotkey this is the only way to ask for a fresh list.
        self.rescan.start(ctx);
    }

    pub(super) fn hide(&mut self, ctx: &egui::Context) {
        self.prefs.save_if_changed();
        // An unconfirmed layout does not outlive the window being hidden.
        self.cancel_layout();
        self.close_prompts();
        if self.hotkey.active().is_some() {
            self.visible = false;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    /// Returns to the search page, ready for typing.
    pub(super) fn show_search(&mut self) {
        self.close_prompts();
        self.view = View::Search;
        self.focus_box = true;
    }

    pub(super) fn open_settings(&mut self) {
        self.close_prompts();
        self.prefs.refresh_autostart();
        self.view = View::Settings;
    }

    /// Recording and confirming do not outlive the page they were started on.
    pub(super) fn close_prompts(&mut self) {
        self.recorder.stop();
        self.uninstaller.confirming = false;
    }
}
