//! The settings button. Its icon is painted rather than typed, because egui's
//! default fonts have no gear glyph.

use std::f32::consts::TAU;

use eframe::egui::{
    self, Role, Sense, Shape, Stroke, TextStyle, Vec2, WidgetInfo, emath::Rot2, vec2,
};

use super::{theme::Palette, widgets};

const TEETH: u8 = 8;

/// The height and width of the button at the current text size.
pub(super) fn gear_side(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&TextStyle::Heading) + 12.0
}

/// A raised square key showing a gear; `hint` is its tooltip and accessible name.
pub(super) fn gear_button(ui: &mut egui::Ui, palette: &Palette, hint: &str) -> bool {
    let side = gear_side(ui);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), hint));

    // The gear turns half a tooth while pointed at.
    let turn = ui.ctx().animate_bool(response.id, response.hovered()) * TAU / 16.0;
    let color = if response.hovered() || response.has_focus() {
        palette.accent
    } else {
        palette.text
    };
    let painter = ui.painter();
    let face = widgets::raised(painter, rect, &response, palette.panel, palette);
    let center = face.center();
    let radius = face.height() * 0.36;
    painter.circle_stroke(center, radius * 0.52, Stroke::new(radius * 0.34, color));
    let rotation = Rot2::from_angle(turn);
    for tooth in 0..TEETH {
        let out = rotation * direction(tooth);
        let side_way = vec2(-out.y, out.x);
        let corner =
            |reach: f32, half: f32| center + out * radius * reach + side_way * radius * half;
        painter.add(Shape::convex_polygon(
            vec![
                corner(0.6, -0.22),
                corner(1.0, -0.13),
                corner(1.0, 0.13),
                corner(0.6, 0.22),
            ],
            color,
            Stroke::NONE,
        ));
    }
    response.on_hover_text(hint).clicked()
}

/// Unit vector from the centre towards one of the evenly spaced teeth.
fn direction(tooth: u8) -> Vec2 {
    Vec2::angled(TAU * f32::from(tooth) / f32::from(TEETH))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teeth_are_unit_length_and_evenly_spaced() {
        let step = (TAU / f32::from(TEETH)).cos();
        for tooth in 0..TEETH {
            let (here, next) = (direction(tooth), direction(tooth + 1));
            assert!((here.length() - 1.0).abs() < 1e-5);
            assert!((here.dot(next) - step).abs() < 1e-5);
        }
    }
}
