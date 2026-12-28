//! General triangles: exact per-row spans with a top-left fill rule.

use egui::epaint::Vertex;

use super::blend::Source;
use super::geometry::{HALF, ONE, Point, first_center};
use super::target::{Bounds, Target};
use super::texture::Texture;

/// A directed edge; the inside is where `cross + bias >= 0`.
#[derive(Clone, Copy)]
struct Edge {
    from: Point,
    dx: i64,
    dy: i64,
    bias: i64,
}

impl Edge {
    fn new(from: Point, to: Point) -> Self {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        // Pixels exactly on an edge belong to top and left edges only.
        let top_left = dy < 0 || (dy == 0 && dx > 0);
        let bias = if top_left { 0 } else { -1 };
        Self { from, dx, dy, bias }
    }

    /// Narrows `span` to the pixels of row `y` on the inner side.
    fn narrow(self, y: i64, (x0, x1): (i64, i64)) -> (i64, i64) {
        let py = y * ONE + HALF - self.from.y;
        // The edge function at pixel `x` is `base - x * step`.
        let base = self.dx * py - self.dy * (HALF - self.from.x) + self.bias;
        let step = self.dy * ONE;
        if step > 0 {
            (x0, x1.min(base.div_euclid(step) + 1))
        } else if step < 0 {
            (x0.max(-base.div_euclid(-step)), x1)
        } else if base >= 0 {
            (x0, x1)
        } else {
            (x0, x0)
        }
    }
}

/// An attribute that varies linearly across the screen.
#[derive(Clone, Copy)]
struct Plane {
    origin: f32,
    dx: f32,
    dy: f32,
}

impl Plane {
    fn at(self, x: f32, y: f32) -> f32 {
        self.origin + self.dx * x + self.dy * y
    }
}

/// Builds planes from the values at the three corners.
struct Gradients {
    origin: [f32; 2],
    side1: [f32; 2],
    side2: [f32; 2],
    det: f32,
}

impl Gradients {
    fn new([a, b, c]: [Point; 3]) -> Self {
        let pixels = |v: i64| v as f32 / ONE as f32;
        let side1 = [pixels(b.x - a.x), pixels(b.y - a.y)];
        let side2 = [pixels(c.x - a.x), pixels(c.y - a.y)];
        Self {
            origin: [pixels(a.x), pixels(a.y)],
            side1,
            side2,
            det: side1[0] * side2[1] - side1[1] * side2[0],
        }
    }

    fn plane(&self, [a, b, c]: [f32; 3]) -> Plane {
        let dx = ((b - a) * self.side2[1] - (c - a) * self.side1[1]) / self.det;
        let dy = ((c - a) * self.side1[0] - (b - a) * self.side2[0]) / self.det;
        Plane {
            origin: a - dx * self.origin[0] - dy * self.origin[1],
            dx,
            dy,
        }
    }
}

pub(super) fn draw(
    target: &mut Target<'_>,
    texture: &Texture,
    vertices: &[Vertex; 3],
    pixels_per_point: f32,
) {
    let [a, mut b, mut c] = *vertices;
    if [a, b, c].iter().all(|v| v.color.to_array() == [0; 4]) {
        return;
    }
    let point = |v: &Vertex| Point::new(v.pos, pixels_per_point);
    let (Some(pa), Some(mut pb), Some(mut pc)) = (point(&a), point(&b), point(&c)) else {
        return;
    };
    let area = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
    if area == 0 {
        return;
    }
    // Either winding is drawn: make it clockwise on screen.
    if area < 0 {
        std::mem::swap(&mut pb, &mut pc);
        std::mem::swap(&mut b, &mut c);
    }
    let corners = [a, b, c];

    let bounds = Bounds {
        x0: first_center(pa.x.min(pb.x).min(pc.x)),
        y0: first_center(pa.y.min(pb.y).min(pc.y)),
        x1: first_center(pa.x.max(pb.x).max(pc.x)) + 1,
        y1: first_center(pa.y.max(pb.y).max(pc.y)),
    }
    .intersect(target.clip());
    if bounds.is_empty() {
        return;
    }

    let edges = [Edge::new(pa, pb), Edge::new(pb, pc), Edge::new(pc, pa)];
    let shader = Shader::new(texture, &corners, [pa, pb, pc]);
    for y in bounds.y0..bounds.y1 {
        let (x0, x1) = edges
            .iter()
            .fold((bounds.x0, bounds.x1), |span, edge| edge.narrow(y, span));
        if let Some(span) = target.span(y, x0, x1) {
            shader.shade(span, x0, y);
        }
    }
}

/// How the pixels of one triangle get their color.
enum Shader<'a> {
    Flat(Source),
    Smooth {
        color: [Plane; 4],
        texel: [u8; 4],
    },
    Textured {
        color: [Plane; 4],
        uv: [Plane; 2],
        texture: &'a Texture,
    },
}

impl<'a> Shader<'a> {
    fn new(texture: &'a Texture, corners: &[Vertex; 3], points: [Point; 3]) -> Self {
        let [a, b, c] = corners;
        let same_uv = a.uv == b.uv && a.uv == c.uv;
        if same_uv && a.color == b.color && a.color == c.color {
            let texel = texture.sample_uv(a.uv.x, a.uv.y);
            return Self::Flat(Source::modulate(a.color.to_array(), texel));
        }
        let gradients = Gradients::new(points);
        let channels = corners.map(|v| v.color.to_array().map(f32::from));
        let color = std::array::from_fn(|i| gradients.plane(channels.map(|c| c[i])));
        if same_uv {
            let texel = texture.sample_uv(a.uv.x, a.uv.y);
            Self::Smooth { color, texel }
        } else {
            let uv = [
                gradients.plane([a.uv.x, b.uv.x, c.uv.x]),
                gradients.plane([a.uv.y, b.uv.y, c.uv.y]),
            ];
            Self::Textured { color, uv, texture }
        }
    }

    /// Fills `span`, which starts at pixel `(x, y)`.
    fn shade(&self, span: &mut [u32], x: i64, y: i64) {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let rgba =
            |planes: &[Plane; 4], x: f32| -> [u8; 4] { planes.map(|p| (p.at(x, y) + 0.5) as u8) };
        match self {
            Self::Flat(source) => source.fill(span),
            Self::Smooth { color, texel } => {
                for (i, pixel) in span.iter_mut().enumerate() {
                    let source = Source::modulate(rgba(color, x + i as f32), *texel);
                    *pixel = source.over(*pixel);
                }
            }
            Self::Textured { color, uv, texture } => {
                for (i, pixel) in span.iter_mut().enumerate() {
                    let x = x + i as f32;
                    let texel = texture.sample_uv(uv[0].at(x, y), uv[1].at(x, y));
                    *pixel = Source::modulate(rgba(color, x), texel).over(*pixel);
                }
            }
        }
    }
}
