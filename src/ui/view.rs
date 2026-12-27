//! Draws the search box, errors and result list.

use eframe::egui;

use super::Launcher;

impl Launcher {
    /// Draws the window; returns true if a result was clicked.
    pub(super) fn draw(&mut self, ui: &mut egui::Ui) -> bool {
        let search_box = ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Type to search")
                .font(egui::TextStyle::Heading)
                .desired_width(f32::INFINITY),
        );
        // It is the only input, so it always keeps keyboard focus.
        search_box.request_focus();
        if search_box.changed() {
            self.launch_error = None;
            self.refresh();
        }

        let errors = [self.hotkey.as_ref().err(), self.launch_error.as_ref()];
        for error in errors.into_iter().flatten() {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }

        let mut clicked = false;
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            for (row, &index) in self.results.iter().enumerate() {
                let Some(app) = self.apps.get(index) else {
                    continue;
                };
                let label = ui.selectable_label(row == self.selected, app.name.as_str());
                if label.clicked() {
                    self.selected = row;
                    clicked = true;
                }
            }
        });
        clicked
    }
}
