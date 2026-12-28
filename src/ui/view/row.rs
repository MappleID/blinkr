//! One row of the result list: marker, icon and name.

use std::path::Path;

use eframe::egui::{
    self, Color32, CornerRadius, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle,
    TextureHandle, WidgetInfo, pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::ui::theme::Palette;

pub(super) struct Row<'a> {
    /// Identifies the row, so an open menu stays with its app.
    pub(super) path: &'a Path,
    pub(super) name: &'a str,
    /// `None` until loaded; a placeholder holds its place.
    pub(super) icon: Option<&'a TextureHandle>,
    pub(super) selected: bool,
    pub(super) height: f32,
}

pub(super) fn result_row(ui: &mut egui::Ui, palette: &Palette, row: &Row<'_>) -> Response {
    let Row {
        path,
        name,
        icon,
        selected,
        height,
    } = *row;
    let font = TextStyle::Body.resolve(ui.style());
    let color = if selected {
        palette.on_accent
    } else {
        palette.text
    };
    let marker = ui
        .painter()
        .layout_no_wrap(">".to_owned(), font.clone(), color);
    let icon_left = marker.size().x + 14.0;
    let side = ui.text_style_height(&TextStyle::Body);
    let indent = icon_left + side + 8.0;
    let width = ui.available_width();
    let mut job = LayoutJob::simple_singleline(name.to_owned(), font, color);
    job.wrap = TextWrapping::truncate_at_width((width - indent - 6.0).max(0.0));
    let text = ui.painter().layout_job(job);
    let truncated = text.elided;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let response = ui.interact(rect, Id::unique(("result row", path)), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), selected, name));

    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, CornerRadius::ZERO, palette.accent);
    } else if response.hovered() {
        painter.rect(
            rect,
            CornerRadius::ZERO,
            palette.panel,
            Stroke::new(1.0, palette.accent),
            StrokeKind::Inside,
        );
    }
    let slot = Rect::from_min_size(
        pos2(rect.left() + icon_left, rect.center().y - side / 2.0),
        vec2(side, side),
    );
    paint_icon(painter, slot, palette, icon);
    let top = rect.center().y - text.size().y / 2.0;
    if selected {
        painter.galley(pos2(rect.left() + 6.0, top), marker, color);
    }
    painter.galley(pos2(rect.left() + indent, top), text, color);
    if truncated {
        response.on_hover_text(name)
    } else {
        response
    }
}

fn paint_icon(
    painter: &egui::Painter,
    slot: Rect,
    palette: &Palette,
    icon: Option<&TextureHandle>,
) {
    match icon {
        Some(texture) => {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), slot, uv, Color32::WHITE);
        }
        None => {
            painter.rect(
                slot.shrink(1.0),
                CornerRadius::ZERO,
                palette.panel,
                Stroke::new(1.0, palette.outline),
                StrokeKind::Inside,
            );
        }
    }
}
