//! The terminal-style title line and the footer of key hints.

use egui::{self, Align, Frame, Layout, RichText, Stroke, TextStyle};

use crate::ui::{MAX_RESULTS, theme::Palette, widgets};

/// The title, with the hotkey hint at the right when there is a hotkey.
pub(in crate::ui) fn header(
    ui: &mut egui::Ui,
    palette: &Palette,
    title: &str,
    hotkey: Option<&str>,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("{title}_"))
                .text_style(TextStyle::Heading)
                .color(palette.accent),
        );
        if let Some(hotkey) = hotkey {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::key_hint(ui, palette, hotkey, "");
            });
        }
    });
    rule(ui, palette);
}

/// Key hints pinned to the bottom; wraps at large text sizes.
pub(in crate::ui) fn footer(
    ui: &mut egui::Ui,
    palette: &Palette,
    keys: &[(&str, &str)],
    summary: Option<&str>,
) {
    egui::Panel::bottom("footer")
        .frame(Frame::NONE)
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| {
            rule(ui, palette);
            ui.horizontal_wrapped(|ui| {
                for &(key, action) in keys {
                    widgets::key_hint(ui, palette, key, action);
                }
                if let Some(summary) = summary {
                    widgets::key_hint(ui, palette, "", summary);
                }
            });
        });
}

fn rule(ui: &mut egui::Ui, palette: &Palette) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, palette.outline),
    );
}

/// The search stops at `MAX_RESULTS`, so a full search may not be every match.
/// An unsearched list is complete.
pub(super) fn count_label(count: usize, searching: bool) -> String {
    match (count, searching) {
        (1, true) => "1 match".to_owned(),
        (1, false) => "1 app".to_owned(),
        (n, true) if n >= MAX_RESULTS => format!("top {n}"),
        (n, true) => format!("{n} matches"),
        (n, false) => format!("{n} apps"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_is_worded_and_marks_a_full_list() {
        assert_eq!(count_label(0, true), "0 matches");
        assert_eq!(count_label(1, true), "1 match");
        assert_eq!(count_label(MAX_RESULTS, true), format!("top {MAX_RESULTS}"));
        assert_eq!(count_label(1, false), "1 app");
        assert_eq!(count_label(140, false), "140 apps");
    }
}
