//! The ALL APPS / RECENTS keys under the prompt.

use eframe::egui::{self, Role, Sense, TextStyle, WidgetInfo, vec2};

use crate::{
    types::ListMode,
    ui::{Launcher, theme::Palette, widgets},
};

const TABS: [(ListMode, &str); 2] = [(ListMode::All, "ALL APPS"), (ListMode::Recents, "RECENTS")];

impl Launcher {
    /// Dimmed and inert while a query is typed, since a search ignores the tab.
    pub(super) fn draw_tabs(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let current = self.prefs.settings.list_mode;
        let mut chosen = None;
        ui.add_enabled_ui(self.query.is_empty(), |ui| {
            ui.horizontal(|ui| {
                for (mode, label) in TABS {
                    if tab(ui, palette, label, mode == current) {
                        chosen = Some(mode);
                    }
                }
            });
        });
        if let Some(mode) = chosen {
            self.set_list_mode(mode);
        }
    }
}

/// A slim raised key; the chosen one is filled with the accent.
fn tab(ui: &mut egui::Ui, palette: &Palette, label: &str, selected: bool) -> bool {
    let font = TextStyle::Small.resolve(ui.style());
    let color = if selected {
        palette.on_accent
    } else {
        palette.text
    };
    let text = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let size = text.size() + vec2(20.0, 4.0 + widgets::DEPTH);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), selected, label));
    let fill = if selected {
        palette.accent
    } else {
        palette.panel
    };
    let face = widgets::raised(ui.painter(), rect, &response, fill, palette);
    ui.painter()
        .galley(face.center() - text.size() / 2.0, text, color);
    response.clicked()
}
