//! The result list, drawn as terminal rows.

use std::{ops::Range, path::Path};

use egui::{self, Rect, RichText, ScrollArea, TextStyle, pos2, vec2};

use super::row::{Row, result_row};

use crate::{
    types::ListMode,
    ui::{Launcher, theme::Palette},
};

const ROW_GAP: f32 = 2.0;

impl Launcher {
    /// Lays out only the rows in view. Returns true if one was clicked.
    pub(super) fn draw_results(&mut self, ui: &mut egui::Ui, palette: &Palette) -> bool {
        // Taken even for an empty list, so it cannot mask a later scroll.
        let jumped = std::mem::take(&mut self.scroll_to_top);
        if let Some(answer) = &self.answer {
            return answer_row(ui, palette, answer);
        }
        if self.results.is_empty() {
            ui.label(RichText::new(self.empty_message()).color(palette.dim));
            return false;
        }
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        let height = ui.text_style_height(&TextStyle::Body) + 8.0;
        let mut area = ScrollArea::vertical().auto_shrink(false);
        if jumped {
            area = area.vertical_scroll_offset(0.0);
        }
        let rows = self.results.len();
        let top = ui.cursor().top();
        area.show_rows(ui, height, rows, |ui, range| {
            // Where this frame paints the list, which the area's stored
            // offset may already be ahead of.
            let skipped = range.start as f32 * (height + ROW_GAP);
            self.motion
                .drawn_at(top - ui.cursor().top() + skipped, jumped);
            self.draw_rows(ui, palette, range, height)
        })
        .inner
    }

    fn draw_rows(
        &mut self,
        ui: &mut egui::Ui,
        palette: &Palette,
        range: Range<usize>,
        height: f32,
    ) -> bool {
        // The selected row may be out of view and so not drawn: find it by
        // position, counted from the first row that is.
        if std::mem::take(&mut self.scroll_to_selected) {
            let offset = (self.selected as f32 - range.start as f32) * (height + ROW_GAP);
            let top = ui.cursor().top() + offset;
            let left = ui.cursor().left();
            let target = Rect::from_min_size(pos2(left, top), vec2(ui.available_width(), height));
            ui.scroll_to_rect(target, None);
        }
        let mut clicked = None;
        let mut hide = None;
        let hideable = self.can_hide_apps();
        let visible = self.results.iter().enumerate().take(range.end);
        for (row, &index) in visible.skip(range.start) {
            let Some(app) = self.apps.get(index) else {
                continue;
            };
            let item = Row {
                path: &app.path,
                name: &app.name,
                icon: self.icons.get(&app.path),
                selected: row == self.selected,
                height,
            };
            let response = result_row(ui, palette, &item);
            if response.clicked() {
                clicked = Some(row);
            }
            if hideable {
                response.context_menu(|ui| {
                    if ui.button("Hide from All Apps").clicked() {
                        hide = Some(app.path.clone());
                        ui.close();
                    }
                });
            }
        }
        if let Some(row) = clicked {
            self.selected = row;
        }
        if let Some(path) = hide {
            self.hidden.hide(path);
            self.refresh();
            ui.ctx().request_repaint();
        }
        clicked.is_some()
    }

    /// Hiding only affects All Apps, so it is only offered there.
    pub(super) fn can_hide_apps(&self) -> bool {
        self.query.is_empty() && self.prefs.settings.list_mode == ListMode::All
    }

    fn empty_message(&self) -> String {
        if self.apps.is_empty() {
            "no apps found".to_owned()
        } else if !self.query.is_empty() {
            format!("no match for \"{}\"", self.query)
        } else if self.prefs.settings.list_mode == ListMode::Recents {
            "nothing here yet: RECENTS lists only apps you open from this launcher".to_owned()
        } else {
            "no apps to list: type to search".to_owned()
        }
    }
}

/// The value of a typed sum, as the only row. Returns true if clicked.
fn answer_row(ui: &mut egui::Ui, palette: &Palette, answer: &str) -> bool {
    let name = format!("= {answer}");
    let row = Row {
        path: Path::new("calculator answer"),
        name: &name,
        icon: None,
        selected: true,
        height: ui.text_style_height(&TextStyle::Body) + 8.0,
    };
    result_row(ui, palette, &row).clicked()
}
