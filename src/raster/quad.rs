//! Fast path for axis-aligned rectangles: fills, glyphs and icons.

use egui::Color32;
use egui::epaint::Vertex;

use super::blend::Source;
use super::geometry::{ONE, Point, first_center};
use super::target::{Bounds, Target};
use super::texture::Texture;

/// Fixed-point one for texel stepping.
const TEXEL: i64 = 1 << 16;

/// A single-colored rectangle whose `u` follows `x` and `v` follows `y`.
pub(super) struct Quad {
    min: Point,
    max: Point,
    uv_min: [f32; 2],
    uv_max: [f32; 2],
    color: Color32,
}

impl Quad {
    /// Recognizes two triangles that exactly tile such a rectangle.
    pub(super) fn detect(a: &[Vertex; 3], b: &[Vertex; 3], pixels_per_point: f32) -> Option<Self> {
        let color = a[0].color;
        if a.iter().chain(b).any(|v| v.color != color) {
            return None;
        }
        let all = a.iter().chain(b);
        let (mut lo, mut hi) = (a[0].pos, a[0].pos);
        for v in all {
            lo = lo.min(v.pos);
            hi = hi.max(v.pos);
        }
        if !(lo.x < hi.x && lo.y < hi.y) {
            return None;
        }

        let mut uv_x = [None; 2];
        let mut uv_y = [None; 2];
        // Each corner is numbered 0..4: bit 0 is right, bit 1 is bottom.
        let mut missing = [0; 2];
        for (triangle, missing) in [a, b].into_iter().zip(&mut missing) {
            let mut seen = 0u8;
            for v in triangle {
                let right = usize::from(v.pos.x == hi.x);
                let bottom = usize::from(v.pos.y == hi.y);
                if (right == 0 && v.pos.x != lo.x) || (bottom == 0 && v.pos.y != lo.y) {
                    return None;
                }
                let u = uv_x.get_mut(right)?.get_or_insert(v.uv.x);
                let w = uv_y.get_mut(bottom)?.get_or_insert(v.uv.y);
                if *u != v.uv.x || *w != v.uv.y {
                    return None;
                }
                seen |= 1 << (right + 2 * bottom);
            }
            if seen.count_ones() != 3 {
                return None;
            }
            *missing = (!seen & 0xF).trailing_zeros();
        }
        // The halves do not overlap only if they leave out opposite corners.
        if missing[0] + missing[1] != 3 {
            return None;
        }

        Some(Self {
            min: Point::new(lo, pixels_per_point)?,
            max: Point::new(hi, pixels_per_point)?,
            uv_min: [uv_x[0]?, uv_y[0]?],
            uv_max: [uv_x[1]?, uv_y[1]?],
            color,
        })
    }

    pub(super) fn draw(&self, target: &mut Target<'_>, texture: &Texture) {
        let color = self.color.to_array();
        if color == [0; 4] {
            return;
        }
        let area = Bounds {
            x0: first_center(self.min.x),
            y0: first_center(self.min.y),
            x1: first_center(self.max.x),
            y1: first_center(self.max.y),
        }
        .intersect(target.clip());
        if area.is_empty() {
            return;
        }

        if self.uv_min == self.uv_max {
            let [u, v] = self.uv_min;
            let source = Source::modulate(color, texture.sample_uv(u, v));
            for y in area.y0..area.y1 {
                if let Some(span) = target.span(y, area.x0, area.x1) {
                    source.fill(span);
                }
            }
        } else {
            self.draw_textured(target, texture, area);
        }
    }

    fn draw_textured(&self, target: &mut Target<'_>, texture: &Texture, area: Bounds) {
        let color = self.color.to_array();
        let [width, height] = texture.size();
        let axis = |min: i64, max: i64, uv0: f32, uv1: f32, size: f32, first: i64| {
            let pixel = ONE as f64;
            let origin = f64::from(uv0) * f64::from(size);
            let step = f64::from(uv1 - uv0) * f64::from(size) * pixel / (max - min) as f64;
            let offset = first as f64 + 0.5 - min as f64 / pixel;
            let start = origin + offset * step - 0.5;
            let fixed = |v: f64| (v * TEXEL as f64).round() as i64;
            let step = fixed(step);
            // Snap float noise so that pixel-aligned glyphs copy texels exactly.
            let step = if (step - TEXEL).abs() <= 16 {
                TEXEL
            } else {
                step
            };
            (fixed(start), step)
        };
        let (u0, du) = axis(
            self.min.x,
            self.max.x,
            self.uv_min[0],
            self.uv_max[0],
            width,
            area.x0,
        );
        let (v0, dv) = axis(
            self.min.y,
            self.max.y,
            self.uv_min[1],
            self.uv_max[1],
            height,
            area.y0,
        );
        // Round to the 1/256 texel precision of the sampler.
        let (u0, v0) = (u0 + 128, v0 + 128);
        let on_texel = |v: i64| (v >> 8) & 255 == 0;
        let aligned = du == TEXEL && dv == TEXEL && on_texel(u0) && on_texel(v0);

        for (row, y) in (area.y0..area.y1).enumerate() {
            let Some(span) = target.span(y, area.x0, area.x1) else {
                continue;
            };
            let v = v0 + row as i64 * dv;
            if aligned && let Some(texels) = texture.row(u0 >> 16, v >> 16, span.len()) {
                for (pixel, &texel) in span.iter_mut().zip(texels) {
                    if texel != [0; 4] {
                        *pixel = Source::modulate(color, texel).over(*pixel);
                    }
                }
                continue;
            }
            let mut u = u0;
            for pixel in span {
                let texel = texture.sample(u >> 8, v >> 8);
                if texel != [0; 4] {
                    *pixel = Source::modulate(color, texel).over(*pixel);
                }
                u += du;
            }
        }
    }
}
