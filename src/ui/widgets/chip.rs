//! Push buttons and selectable chips.

use eframe::egui::{
    self, Color32, CornerRadius, Mesh, Painter, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, TextStyle, WidgetInfo, pos2, vec2,
};

use super::{DEPTH, raised};
use crate::ui::theme::Palette;

const PADDING: f32 = 10.0;

/// A plain raised button.
pub(in crate::ui) fn button(ui: &mut egui::Ui, palette: &Palette, label: &str) -> Response {
    draw(ui, palette, label, None, None)
}

/// One choice of several; `swatch` previews a theme's colours.
pub(in crate::ui) fn chip(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    selected: bool,
    swatch: Option<&Palette>,
) -> Response {
    draw(ui, palette, label, Some(selected), swatch)
}

fn draw(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    selected: Option<bool>,
    swatch: Option<&Palette>,
) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let on = selected == Some(true);
    let color = if on { palette.on_accent } else { palette.text };
    let text = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let height = text.size().y + 8.0;
    let preview = if swatch.is_some() {
        vec2(height * 1.2, height - 10.0)
    } else {
        vec2(0.0, 0.0)
    };
    let gap = if swatch.is_some() { 8.0 } else { 0.0 };
    let size = vec2(
        PADDING * 2.0 + preview.x + gap + text.size().x,
        height + DEPTH,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| match selected {
        Some(on) => WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, label),
        None => WidgetInfo::labeled(Role::Button, ui.is_enabled(), label),
    });

    let fill = if on { palette.accent } else { palette.panel };
    let painter = ui.painter();
    let face = raised(painter, rect, &response, fill, palette);
    let mut x = face.left() + PADDING;
    if let Some(theme) = swatch {
        let area = Rect::from_min_size(pos2(x, face.center().y - preview.y / 2.0), preview);
        paint_swatch(painter, area, theme, palette.outline);
        x = area.right() + gap;
    }
    painter.galley(pos2(x, face.center().y - text.size().y / 2.0), text, color);
    response
}

/// The theme's background gradient with a stripe of its accent.
fn paint_swatch(painter: &Painter, rect: Rect, theme: &Palette, outline: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), theme.top);
    mesh.colored_vertex(rect.right_top(), theme.top);
    mesh.colored_vertex(rect.right_bottom(), theme.bottom);
    mesh.colored_vertex(rect.left_bottom(), theme.bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
    let stripe = rect.with_min_x(rect.right() - rect.width() * 0.35);
    painter.rect_filled(stripe.shrink(2.0), CornerRadius::ZERO, theme.accent);
    painter.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, outline),
        StrokeKind::Outside,
    );
}
