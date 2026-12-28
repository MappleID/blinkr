use eframe::egui::{Pos2, Rgba};

use super::*;

fn luminance(color: Color32) -> f32 {
    let linear = Rgba::from(color);
    0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
}

/// WCAG contrast ratio, from 1 to 21.
fn contrast(one: Color32, other: Color32) -> f32 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

fn assert_contrast(theme: Theme, what: &str, fore: Color32, back: Color32, minimum: f32) {
    let ratio = contrast(fore, back);
    assert!(ratio >= minimum, "{theme:?} {what}: {ratio:.2} < {minimum}");
}

#[test]
fn text_is_readable_on_every_surface() {
    for (theme, _) in THEMES {
        let colors = palette(theme);
        let visuals = visuals(&colors);
        let middle = colors.top.lerp_to_gamma(colors.bottom, 0.5);
        for back in [colors.top, middle, colors.bottom, colors.panel] {
            assert_contrast(theme, "text", colors.text, back, 7.0);
            assert_contrast(theme, "dim", colors.dim, back, 4.5);
            assert_contrast(theme, "accent", colors.accent, back, 4.5);
            assert_contrast(theme, "error", ERROR, back, 4.5);
            assert_contrast(theme, "warning", WARNING, back, 4.5);
        }
        assert_contrast(theme, "on accent", colors.on_accent, colors.accent, 4.5);
        for widget in [visuals.widgets.hovered, visuals.widgets.active] {
            assert_contrast(theme, "widget", colors.text, widget.weak_bg_fill, 4.5);
        }
        let selection = visuals.selection;
        assert_contrast(
            theme,
            "selection",
            selection.stroke.color,
            selection.bg_fill,
            4.5,
        );
    }
}

#[test]
fn apply_themes_both_styles_and_stays_dark() {
    let ctx = egui::Context::default();
    for (theme, _) in THEMES {
        apply(&ctx, theme);
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        for style in [egui::Theme::Dark, egui::Theme::Light] {
            let visuals = &ctx.style_of(style).visuals;
            assert_eq!(visuals.panel_fill, palette(theme).top);
            assert_eq!(visuals.widgets.inactive.corner_radius, RADIUS);
        }
    }
}

#[test]
fn only_gradients_use_a_mesh() {
    let rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(10.0, 10.0));
    for (theme, _) in THEMES {
        let colors = palette(theme);
        match background(rect, &colors) {
            Shape::Mesh(mesh) => {
                assert_ne!(colors.top, colors.bottom);
                assert!(mesh.is_valid());
            }
            _ => assert_eq!(colors.top, colors.bottom),
        }
    }
}
