//! An on/off toggle switch with its label.

use eframe::egui::{
    self, Align2, CornerRadius, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle,
    WidgetInfo, pos2, vec2,
};

use super::{DEPTH, raised};
use crate::ui::theme::Palette;

const GAP: f32 = 10.0;

/// Clicking anywhere on the switch or its label flips `on`.
pub(in crate::ui) fn switch(
    ui: &mut egui::Ui,
    palette: &Palette,
    on: &mut bool,
    label: &str,
) -> Response {
    let enabled = ui.is_enabled();
    let body = TextStyle::Body.resolve(ui.style());
    let small = TextStyle::Small.resolve(ui.style());
    let height = ui.text_style_height(&TextStyle::Body) + 4.0;
    let track = vec2(height * 2.6, height + DEPTH);
    let color = if enabled { palette.text } else { palette.dim };
    let wrap = (ui.available_width() - track.x - GAP).max(0.0);
    let text = ui.painter().layout(label.to_owned(), body, color, wrap);
    let size = vec2(track.x + GAP + text.size().x, track.y.max(text.size().y));
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *on, label));

    let painter = ui.painter();
    let slot = Rect::from_min_size(pos2(rect.left(), rect.center().y - track.y / 2.0), track);
    let active = *on && enabled;
    let edge = if response.hovered() || response.has_focus() {
        palette.accent
    } else {
        palette.outline
    };
    painter.rect(
        slot,
        CornerRadius::ZERO,
        if active {
            palette.accent
        } else {
            palette.panel
        },
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    let (knob, word) = halves(slot.shrink(2.0), *on);
    let knob_fill = if active {
        palette.panel
    } else {
        palette.outline
    };
    raised(painter, knob, &response, knob_fill, palette);
    painter.text(
        word.center(),
        Align2::CENTER_CENTER,
        if *on { "ON" } else { "OFF" },
        small,
        if active {
            palette.on_accent
        } else {
            palette.dim
        },
    );
    painter.galley(
        pos2(slot.right() + GAP, rect.center().y - text.size().y / 2.0),
        text,
        color,
    );
    response
}

/// The knob's half and the word's half: the knob sits right when on.
fn halves(track: Rect, on: bool) -> (Rect, Rect) {
    let (left, right) = track.split_left_right_at_fraction(0.5);
    if on { (right, left) } else { (left, right) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knob_moves_right_when_on() {
        let track = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 20.0));
        let (on_knob, on_word) = halves(track, true);
        let (off_knob, _) = halves(track, false);
        assert!(on_knob.left() > off_knob.left());
        assert_eq!(on_word, off_knob);
    }
}
