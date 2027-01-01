//! The per-frame loop: hotkey, keys, focus and what the drawing asked for.

use egui::{self, ViewportCommand};

use super::{Launcher, SEARCH_ID, View, input, input::Keys, selection, view::Action};
use crate::{
    types::{Layout, WindowWants},
    window::Frontend,
};

impl Frontend for Launcher {
    // Still called while the window is hidden.
    fn logic(&mut self, ctx: &egui::Context) {
        self.icons.drain(ctx);
        self.apply_rescan(ctx);
        let asked = self
            .shows
            .as_ref()
            .is_some_and(|shows| shows.try_iter().count() > 0);
        if asked && !self.uninstaller.done {
            self.bring_up(ctx);
        }
        if self.hotkey.take_pressed() && !self.uninstaller.done {
            if self.recorder.active {
                self.record_current();
            } else if self.visible {
                self.hide(ctx);
            } else {
                self.show(ctx);
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        self.frame(ui);
    }

    fn wants(&self) -> WindowWants {
        let (layout, editing) = match self.view {
            View::EditLayout(draft) => (draft, true),
            View::Search | View::Settings => (self.prefs.settings.layout, false),
        };
        WindowWants {
            layout,
            editing,
            blur: self.prefs.settings.motion_blur && self.motion.scrolling(),
        }
    }

    fn moved(&mut self, layout: Layout) {
        self.move_layout(layout);
    }

    fn on_exit(&mut self) {
        self.prefs.save_if_changed();
        // The window is gone, so stderr is the only place left to report to.
        if let Some(error) = self.prefs.save_error() {
            eprintln!("{error}");
        }
        for error in [&self.history.error, &self.hidden.error]
            .into_iter()
            .flatten()
        {
            eprintln!("{error}");
        }
    }
}

impl Launcher {
    /// One painted frame.
    pub(super) fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // Sent from a painted frame: the window then never appears.
        if std::mem::take(&mut self.hide_on_first_frame) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        if !self.visible || self.uninstaller.done {
            // Nobody can see or use this frame, so nothing in it may act.
            self.show_window(ui);
            self.motion.begin_frame();
            return;
        }

        self.ensure_focus(&ctx);
        // A focus change repaints, so this sees every loss while shown.
        let lost_focus = self.focus_watch.lost(ctx.input(|i| i.focused));
        if std::mem::take(&mut self.just_shown) {
            ctx.input_mut(input::discard_typing);
        }
        // Takes every key, so none of them does anything else.
        if self.recorder.active {
            self.capture_hotkey(&ctx);
        }
        let keys = ctx.input_mut(Keys::consume);
        let view = self.view;
        let menu_open = egui::Popup::is_any_open(&ctx);
        // Before the box is drawn, so it receives this very keystroke.
        if view == View::Search && ctx.input(|i| input::starts_typing(&i.events)) {
            self.focus_box = true;
        }
        // Before drawing, so this frame already shows the other list.
        if keys.tab && view == View::Search && self.query.is_empty() {
            self.toggle_list_mode();
        }

        self.motion.begin_frame();
        let action = self.show_window(ui);
        if self.motion.scrolling() {
            // A still frame must follow, or the blend would stay on screen.
            ctx.request_repaint();
        }

        if view == View::Search {
            // Tab and arrows must not walk focus onto the buttons while the
            // box is blurred.
            ctx.memory_mut(|memory| {
                if let Some(other) = memory
                    .focused()
                    .filter(|&id| id != egui::Id::unique(SEARCH_ID))
                {
                    memory.surrender_focus(other);
                }
            });
            self.selected = selection::step(self.selected, keys.up, keys.down, self.results.len());
            if keys.up > 0 || keys.down > 0 {
                // The highlight was drawn before the move.
                self.scroll_to_selected = true;
                ctx.request_repaint();
            }
        }
        // A slider drag is written once, when the button is let go.
        if !ctx.input(|i| i.pointer.any_down()) {
            self.prefs.save_if_changed();
        }
        if self.prefs.apply(&ctx) {
            ctx.request_repaint();
        }

        // While editing, only Done, Cancel, Reset, Escape and quit act; losing
        // focus must not hide the window.
        if matches!(view, View::EditLayout(_)) {
            self.finish_layout(&ctx, &keys, action);
        // Escape closes an open menu before it can hide or quit.
        } else if keys.escape && menu_open {
            egui::Popup::close_all(&ctx);
            ctx.request_repaint();
        } else if keys.quit
            || (keys.escape && view == View::Search && self.hotkey.active().is_none())
        {
            self.prefs.save_if_changed();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if keys.escape && view == View::Search {
            self.hide(&ctx);
        } else if keys.escape && self.uninstaller.confirming {
            self.uninstaller.confirming = false;
            ctx.request_repaint();
        } else if action == Action::Uninstall {
            self.uninstall(&ctx);
        } else if keys.escape || action == Action::CloseSettings {
            self.show_search();
            ctx.request_repaint();
        } else if action == Action::EditLayout {
            self.edit_layout();
            ctx.request_repaint();
        } else if action == Action::OpenSettings {
            self.open_settings();
            ctx.request_repaint();
        } else if view == View::Search && (keys.enter || action == Action::Launch) {
            self.launch_selected(&ctx);
        } else if view == View::Search && keys.admin {
            self.run_selected_as_admin(&ctx);
        } else if view == View::Search && keys.location {
            self.open_selected_location(&ctx);
        } else if lost_focus {
            self.hide(&ctx);
        }
    }
}
