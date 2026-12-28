//! CPU rasterizer for egui's tessellated output.

mod blend;
mod geometry;
mod quad;
mod target;
#[cfg(test)]
mod tests;
mod texture;
mod triangle;

use egui::epaint::{Mesh, Primitive, Vertex};
use target::Target;
use texture::{Texture, Textures};

#[derive(Default)]
pub(crate) struct Raster {
    textures: Textures,
}

impl Raster {
    /// Applies `delta.set`; call before `paint`.
    pub(crate) fn update_textures(&mut self, delta: &egui::TexturesDelta) {
        self.textures.set(delta);
    }

    /// Applies `delta.free`; call after `paint`.
    pub(crate) fn free_textures(&mut self, delta: &egui::TexturesDelta) {
        self.textures.free(delta);
    }

    /// Draws into `frame`: `size[0] * size[1]` pixels, row by row, `0x00RRGGBB`.
    pub(crate) fn paint(
        &mut self,
        primitives: &[egui::ClippedPrimitive],
        pixels_per_point: f32,
        frame: &mut [u32],
        size: [usize; 2],
    ) {
        frame.fill(0);
        for clipped in primitives {
            let mut target = Target::new(frame, size, clipped.clip_rect, pixels_per_point);
            if target.clip().is_empty() {
                continue;
            }
            match &clipped.primitive {
                Primitive::Mesh(mesh) => {
                    if let Some(texture) = self.textures.get(mesh.texture_id) {
                        paint_mesh(&mut target, mesh, texture, pixels_per_point);
                    }
                }
                Primitive::Clear(rect) => target.clear(*rect, pixels_per_point),
                Primitive::Callback(_) => {}
            }
        }
    }
}

/// Draws the triangles in order, taking pairs that form a rectangle in one go.
fn paint_mesh(target: &mut Target<'_>, mesh: &Mesh, texture: &Texture, pixels_per_point: f32) {
    let vertex = |index: &u32| mesh.vertices.get(*index as usize).copied();
    let triangle = |indices: &[u32]| -> Option<[Vertex; 3]> {
        match indices {
            [a, b, c, ..] => Some([vertex(a)?, vertex(b)?, vertex(c)?]),
            _ => None,
        }
    };

    let mut rest = mesh.indices.as_slice();
    while let Some((first, tail)) = rest.split_at_checked(3) {
        rest = tail;
        let Some(a) = triangle(first) else {
            continue;
        };
        if let Some(b) = triangle(tail)
            && let Some(quad) = quad::Quad::detect(&a, &b, pixels_per_point)
        {
            quad.draw(target, texture);
            rest = tail.get(3..).unwrap_or_default();
            continue;
        }
        triangle::draw(target, texture, &a, pixels_per_point);
    }
}
