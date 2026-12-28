//! Tactile controls: raised faces, keycaps and section headers.

mod chip;
mod stepper;
mod switch;

pub(super) use chip::{button, chip};
pub(super) use stepper::{size_stepper, stepper};
pub(super) use switch::switch;

use egui::{
    self, Align2, Color32, CornerRadius, Painter, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, Vec2, WidgetInfo, pos2, vec2,
};

use super::theme::Palette;

/// How far a raised face sits above its shadow, and sinks when pressed.
pub(super) const DEPTH: f32 = 3.0;

/// Where the face of a raised control sits inside its rectangle.
fn face_rect(rect: Rect, pressed: bool) -> Rect {
    let top = rect.top() + if pressed { DEPTH } else { 0.0 };
    Rect::from_min_size(
        pos2(rect.left(), top),
        vec2(rect.width(), rect.height() - DEPTH),
    )
}

/// Paints a square-cornered key that sinks while held down; hover and keyboard
/// focus light up its edge. Returns the face, for drawing on.
pub(super) fn raised(
    painter: &Painter,
    rect: Rect,
    response: &Response,
    fill: Color32,
    palette: &Palette,
) -> Rect {
    let face = face_rect(rect, response.is_pointer_button_down_on());
    let edge = if response.hovered() || response.has_focus() {
        palette.accent
    } else {
        palette.outline
    };
    painter.rect_filled(
        rect.with_min_y(rect.top() + DEPTH),
        CornerRadius::ZERO,
        palette.outline,
    );
    painter.rect(
        face,
        CornerRadius::ZERO,
        fill,
        Stroke::new(1.0, edge),
        StrokeKind::Inside,
    );
    face
}

/// A keycap followed by what the key does, e.g. `[ESC] hide`. With no key,
/// just the text, level with its neighbours.
pub(super) fn key_hint(ui: &mut egui::Ui, palette: &Palette, key: &str, action: &str) {
    let font = TextStyle::Small.resolve(ui.style());
    let painter = ui.painter();
    let key_text = painter.layout_no_wrap(key.to_owned(), font.clone(), palette.text);
    let action_text = painter.layout_no_wrap(action.to_owned(), font, palette.dim);
    let mut cap = key_text.size() + vec2(10.0, 4.0 + DEPTH);
    if key.is_empty() {
        cap.x = 0.0;
    }
    let gap = if key.is_empty() || action.is_empty() {
        0.0
    } else {
        5.0
    };
    let size = vec2(cap.x + gap + action_text.size().x, cap.y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response
        .widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, format!("{key} {action}")));

    let painter = ui.painter();
    let cap_rect = Rect::from_min_size(rect.min, cap);
    let face = face_rect(cap_rect, false);
    if !key.is_empty() {
        painter.rect_filled(cap_rect, CornerRadius::ZERO, palette.outline);
        painter.rect(
            face,
            CornerRadius::ZERO,
            palette.panel,
            Stroke::new(1.0, palette.outline),
            StrokeKind::Inside,
        );
        painter.galley(
            face.center() - key_text.size() / 2.0,
            key_text,
            palette.text,
        );
    }
    let middle = pos2(cap_rect.right() + gap, face.center().y);
    let top_left = Align2::LEFT_CENTER.anchor_size(middle, action_text.size());
    painter.galley(top_left.min, action_text, palette.dim);
}

/// A dim `// TITLE` line with a rule running to the right edge.
pub(super) fn section(ui: &mut egui::Ui, palette: &Palette, title: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("// {title}")).color(palette.dim));
        let width = ui.available_width();
        if width > 0.0 {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                Stroke::new(1.0, palette.outline),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressing_sinks_the_face_without_leaving_the_control() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 20.0));
        let (up, down) = (face_rect(rect, false), face_rect(rect, true));
        assert_eq!(down.top() - up.top(), DEPTH);
        assert_eq!(up.size(), down.size());
        assert!(rect.contains_rect(up) && rect.contains_rect(down));
    }
}
