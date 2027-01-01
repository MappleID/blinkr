//! Lays out the window: background, border and the page inside it.

mod chrome;
mod prompt;
mod results;
mod row;
mod tabs;

use egui::{self, CornerRadius, Frame, Margin, Stroke, StrokeKind};

use super::{Launcher, View, theme};
use crate::hotkey;

use chrome::count_label;
pub(super) use chrome::{footer, header};

/// What the user clicked while a frame was drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    None,
    Launch,
    OpenSettings,
    CloseSettings,
    EditLayout,
    /// Keep the edited layout.
    KeepLayout,
    CancelLayout,
    ResetLayout,
    /// Confirmed on the settings page.
    Uninstall,
}

impl Launcher {
    /// Paints the whole window and reports what was clicked.
    pub(super) fn show_window(&mut self, ui: &mut egui::Ui) -> Action {
        let palette = theme::palette(self.prefs.settings.theme);
        let rect = ui.max_rect();
        theme::paint_background(ui.painter(), rect, &palette);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, palette.outline),
            StrokeKind::Inside,
        );
        if let View::EditLayout(draft) = self.view {
            return self.draw_layout_editor(ui, &palette, draft);
        }
        // No fill, so the background shows through.
        egui::CentralPanel::default()
            .frame(Frame::new().inner_margin(Margin::same(10)))
            .show(ui, |ui| self.draw(ui))
            .inner
    }

    fn draw(&mut self, ui: &mut egui::Ui) -> Action {
        match self.view {
            View::Search => self.draw_search(ui),
            View::Settings => self.draw_settings(ui),
            // Drawn by `show_window`, which gives it the whole window.
            View::EditLayout(_) => Action::None,
        }
    }

    fn draw_search(&mut self, ui: &mut egui::Ui) -> Action {
        let palette = theme::palette(self.prefs.settings.theme);
        let shortcut = self.hotkey.active().map(|binding| hotkey::label(&binding));
        header(ui, &palette, "blinkr", shortcut.as_deref());
        let mut action = self.draw_prompt(ui, &palette);
        self.draw_tabs(ui, &palette);
        self.draw_errors(ui);
        // Placed before the list, so the list gets only what is left.
        let escape = if shortcut.is_some() { "hide" } else { "quit" };
        let searching = !self.query.is_empty();
        let enter = if self.answer.is_some() { "copy" } else { "run" };
        let mut keys = vec![("ENTER", enter), ("ESC", escape), ("CTRL+Q", "quit")];
        if !searching {
            keys.insert(1, ("TAB", "switch list"));
        }
        let count = count_label(self.results.len(), searching);
        let count = self.answer.is_none().then_some(count.as_str());
        footer(ui, &palette, &keys, count);

        if self.draw_results(ui, &palette) {
            action = Action::Launch;
        }
        action
    }

    pub(super) fn draw_errors(&self, ui: &mut egui::Ui) {
        let launcher_errors = [
            self.hotkey.error(),
            self.launch_error.as_ref(),
            self.uninstaller.error.as_ref(),
        ];
        let list_errors = [
            self.history.error.as_ref(),
            self.hidden.error.as_ref(),
            self.icons.error.as_ref(),
            self.rescan.error.as_ref(),
        ];
        for error in launcher_errors
            .into_iter()
            .chain(list_errors)
            .flatten()
            .chain(self.prefs.errors())
        {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
    }
}
