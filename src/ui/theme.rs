//! Colour schemes: palettes, egui visuals and the window background.

mod palettes;
#[cfg(test)]
mod tests;

use eframe::egui::{
    self, Color32, CornerRadius, Mesh, Painter, Rect, Shadow, Shape, Stroke, Visuals,
    style::WidgetVisuals,
};

use crate::types::Theme;

pub(super) use palettes::palette;

/// Every theme with its label, solid colours first.
pub(super) const THEMES: [(Theme, &str); 7] = [
    (Theme::Matrix, "Matrix"),
    (Theme::Amber, "Amber"),
    (Theme::Ice, "Ice"),
    (Theme::Graphite, "Graphite"),
    (Theme::Synthwave, "Synthwave"),
    (Theme::Sunset, "Sunset"),
    (Theme::Ocean, "Ocean"),
];

/// Light enough to read on every background, including the warm ones.
const ERROR: Color32 = Color32::from_rgb(255, 170, 170);
const WARNING: Color32 = Color32::from_rgb(255, 205, 90);
const RADIUS: CornerRadius = CornerRadius::same(2);
/// How far hovered and pressed fills lean from the panel towards the accent.
const HOVER_TINT: f32 = 0.18;
const PRESS_TINT: f32 = 0.3;

#[derive(Debug, Clone, Copy)]
pub(super) struct Palette {
    /// Background gradient ends; equal for a solid theme.
    pub(super) top: Color32,
    pub(super) bottom: Color32,
    /// Fill of boxes, buttons and the search prompt.
    pub(super) panel: Color32,
    pub(super) outline: Color32,
    pub(super) text: Color32,
    pub(super) dim: Color32,
    pub(super) accent: Color32,
    /// Text drawn on an accent fill.
    pub(super) on_accent: Color32,
}

/// Sets egui's visuals to match the theme.
pub(super) fn apply(ctx: &egui::Context, theme: Theme) {
    // Every theme is dark, whatever Windows prefers.
    ctx.set_theme(egui::Theme::Dark);
    let visuals = visuals(&palette(theme));
    // Both styles, so a later preference change cannot bring back stock colours.
    ctx.all_styles_mut(|style| style.visuals = visuals.clone());
}

/// Fills `rect` with the theme's colour or vertical gradient.
pub(super) fn paint_background(painter: &Painter, rect: Rect, palette: &Palette) {
    painter.add(background(rect, palette));
}

fn background(rect: Rect, palette: &Palette) -> Shape {
    if palette.top == palette.bottom {
        return Shape::rect_filled(rect, CornerRadius::ZERO, palette.top);
    }
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), palette.top);
    mesh.colored_vertex(rect.right_top(), palette.top);
    mesh.colored_vertex(rect.left_bottom(), palette.bottom);
    mesh.colored_vertex(rect.right_bottom(), palette.bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    Shape::mesh(mesh)
}

fn visuals(palette: &Palette) -> Visuals {
    let tint = |amount| palette.panel.lerp_to_gamma(palette.accent, amount);
    let outline = Stroke::new(1.0, palette.outline);
    let highlight = Stroke::new(1.0, palette.accent);
    let widget = |fill: Color32, bg_stroke: Stroke| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke,
        corner_radius: RADIUS,
        fg_stroke: Stroke::new(1.0, palette.text),
        expansion: 0.0,
    };

    let mut visuals = Visuals::dark();
    visuals.widgets.noninteractive = widget(palette.panel, outline);
    visuals.widgets.inactive = widget(palette.panel, outline);
    // Slider rails and check boxes must stand out from the panel.
    visuals.widgets.inactive.bg_fill = palette.panel.lerp_to_gamma(palette.outline, 0.3);
    visuals.widgets.hovered = widget(tint(HOVER_TINT), highlight);
    // egui also uses the active text colour for strong text on the background,
    // so it stays the ordinary text colour rather than `on_accent`.
    visuals.widgets.active = widget(tint(PRESS_TINT), highlight);
    visuals.widgets.open = widget(tint(HOVER_TINT), highlight);
    // The stroke is both the text on a selection and a focused box's outline.
    visuals.selection.bg_fill = tint(PRESS_TINT);
    visuals.selection.stroke = Stroke::new(1.0, palette.text);

    visuals.weak_text_color = Some(palette.dim);
    visuals.hyperlink_color = palette.accent;
    visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent);
    visuals.error_fg_color = ERROR;
    visuals.warn_fg_color = WARNING;
    visuals.panel_fill = palette.top;
    visuals.window_fill = palette.panel;
    visuals.window_stroke = outline;
    visuals.faint_bg_color = palette.panel;
    visuals.extreme_bg_color = palette.panel;
    visuals.window_corner_radius = RADIUS;
    visuals.menu_corner_radius = RADIUS;
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.slider_trailing_fill = true;
    visuals
}
