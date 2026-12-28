//! A number set with minus and plus keys, with a segmented level meter.

use egui::{self, CornerRadius, Sense, vec2};

use super::button;
use crate::ui::theme::Palette;

const CELL_WIDTH: f32 = 8.0;

/// Steps `value` by one within `min..=max`.
pub(in crate::ui) fn stepper(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut u8,
    min: u8,
    max: u8,
) {
    ui.horizontal_wrapped(|ui| {
        let lower = ui.add_enabled_ui(*value > min, |ui| button(ui, palette, "-"));
        if lower.inner.clicked() {
            *value = step(*value, false, min, max);
        }
        ui.label(format!("{value} pt"));
        let raise = ui.add_enabled_ui(*value < max, |ui| button(ui, palette, "+"));
        if raise.inner.clicked() {
            *value = step(*value, true, min, max);
        }
        meter(ui, palette, *value, min, max);
    });
}

/// Moves a window dimension by `by` within `min..=max`.
pub(in crate::ui) fn size_stepper(
    ui: &mut egui::Ui,
    palette: &Palette,
    name: &str,
    value: &mut u16,
    (min, max): (u16, u16),
    by: u16,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(name);
        let lower = ui.add_enabled_ui(*value > min, |ui| button(ui, palette, "-"));
        if lower.inner.clicked() {
            *value = value.saturating_sub(by).clamp(min, max);
        }
        ui.label(format!("{value} pt"));
        let raise = ui.add_enabled_ui(*value < max, |ui| button(ui, palette, "+"));
        if raise.inner.clicked() {
            *value = value.saturating_add(by).clamp(min, max);
        }
    });
}

fn meter(ui: &mut egui::Ui, palette: &Palette, value: u8, min: u8, max: u8) {
    let height = ui.text_style_height(&egui::TextStyle::Body);
    let cells = f32::from(max.saturating_sub(min)) + 1.0;
    let size = vec2(cells * (CELL_WIDTH + 2.0), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut left = rect.left();
    for level in min..=max {
        let cell =
            egui::Rect::from_min_size(egui::pos2(left, rect.top()), vec2(CELL_WIDTH, height));
        let fill = if level <= value {
            palette.accent
        } else {
            palette.outline
        };
        ui.painter().rect_filled(cell, CornerRadius::ZERO, fill);
        left += CELL_WIDTH + 2.0;
    }
}

fn step(value: u8, up: bool, min: u8, max: u8) -> u8 {
    let next = if up {
        value.saturating_add(1)
    } else {
        value.saturating_sub(1)
    };
    next.max(min).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stay_in_range() {
        assert_eq!(step(14, true, 12, 22), 15);
        assert_eq!(step(14, false, 12, 22), 13);
        assert_eq!(step(22, true, 12, 22), 22);
        assert_eq!(step(12, false, 12, 22), 12);
        assert_eq!(step(u8::MAX, true, 0, u8::MAX), u8::MAX);
    }
}
