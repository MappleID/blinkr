use egui::epaint::{ImageDelta, Mesh, Primitive, Vertex, WHITE_UV};
use egui::{ClippedPrimitive, Color32, ColorImage, Pos2, Rect, TextureId, TextureOptions, pos2};

use super::Raster;

mod bench;
mod textured;

const ID: TextureId = TextureId::Managed(0);
const SIZE: [usize; 2] = [16, 16];

fn set(raster: &mut Raster, delta: ImageDelta) {
    let mut textures = egui::TexturesDelta::default();
    textures.push(ID, delta);
    raster.update_textures(&textures);
    textures.clear();
}

/// A raster whose 4x4 texture is opaque white at (0, 0), else numbered grays.
fn raster() -> Raster {
    let pixels = (0..16u8)
        .map(|i| Color32::from_gray(if i == 0 { 255 } else { i * 10 }))
        .collect();
    let mut raster = Raster::default();
    let image = ColorImage::new([4, 4], pixels);
    set(&mut raster, ImageDelta::full(image, TextureOptions::LINEAR));
    raster
}

fn vertex(pos: Pos2, uv: Pos2, color: Color32) -> Vertex {
    Vertex { pos, uv, color }
}

fn mesh(vertices: Vec<Vertex>, indices: Vec<u32>, clip_rect: Rect) -> ClippedPrimitive {
    let mesh = Mesh {
        indices,
        vertices,
        texture_id: ID,
    };
    ClippedPrimitive {
        clip_rect,
        primitive: Primitive::Mesh(mesh),
    }
}

fn solid(corners: [Pos2; 4], color: Color32, clip: Rect) -> ClippedPrimitive {
    let vertices = corners.map(|p| vertex(p, WHITE_UV, color)).to_vec();
    mesh(vertices, vec![0, 1, 2, 0, 2, 3], clip)
}

fn corners(r: Rect) -> [Pos2; 4] {
    [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
    ]
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
}

fn paint(raster: &mut Raster, primitives: &[ClippedPrimitive], ppp: f32) -> Vec<u32> {
    let mut frame = vec![0x00AB_CDEF; SIZE[0] * SIZE[1]];
    raster.paint(primitives, ppp, &mut frame, SIZE);
    frame
}

/// Every pixel is `value` inside the pixel rectangle and black outside it.
fn assert_rect(frame: &[u32], [x0, y0, x1, y1]: [usize; 4], value: u32) {
    for (i, &pixel) in frame.iter().enumerate() {
        let (x, y) = (i % SIZE[0], i / SIZE[0]);
        let inside = (x0..x1).contains(&x) && (y0..y1).contains(&y);
        assert_eq!(pixel, if inside { value } else { 0 }, "at {x},{y}");
    }
}

const HALF_RED: Color32 = Color32::from_rgba_premultiplied(100, 0, 0, 128);

#[test]
fn translucent_rect_blends_each_pixel_once() {
    let quad = solid(
        corners(rect(2.0, 3.0, 11.0, 9.0)),
        HALF_RED,
        Rect::EVERYTHING,
    );
    let frame = paint(&mut raster(), &[quad], 1.0);
    assert_rect(&frame, [2, 3, 11, 9], 0x0064_0000);
}

#[test]
fn shared_edges_of_general_triangles_have_no_gaps_or_overlap() {
    // A fan around an interior point that sits on a pixel center, both windings.
    let hub = pos2(7.5, 7.5);
    let ring = corners(rect(1.0, 1.0, 14.0, 13.0));
    let mut vertices = vec![vertex(hub, WHITE_UV, HALF_RED)];
    vertices.extend(ring.map(|p| vertex(p, WHITE_UV, HALF_RED)));
    let fan = mesh(
        vertices,
        vec![0, 1, 2, 3, 0, 2, 0, 3, 4, 1, 0, 4],
        Rect::EVERYTHING,
    );
    let frame = paint(&mut raster(), &[fan], 1.0);
    assert_rect(&frame, [1, 1, 14, 13], 0x0064_0000);

    let slanted = [
        pos2(2.5, 2.0),
        pos2(12.5, 2.0),
        pos2(14.5, 12.0),
        pos2(4.5, 12.0),
    ];
    let shape = solid(slanted, HALF_RED, Rect::EVERYTHING);
    let frame = paint(&mut raster(), &[shape], 1.0);
    assert!(frame.iter().all(|&p| p == 0 || p == 0x0064_0000));
    assert_eq!(frame.iter().filter(|&&p| p != 0).count(), 100);
}

#[test]
fn gradient_triangles_interpolate_color() {
    let ring = corners(rect(0.0, 0.0, 16.0, 16.0));
    let colors = [
        Color32::BLACK,
        Color32::WHITE,
        Color32::WHITE,
        Color32::BLACK,
    ];
    let vertices = std::array::from_fn::<_, 4, _>(|i| vertex(ring[i], WHITE_UV, colors[i]));
    let shape = mesh(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3], Rect::EVERYTHING);
    let frame = paint(&mut raster(), &[shape], 1.0);
    assert_eq!(frame[0], 0x0008_0808);
    assert_eq!(frame[8 * 16 + 15], 0x00F7_F7F7);
}

#[test]
fn clip_rect_is_scaled_and_rounded() {
    let all = corners(rect(0.0, 0.0, 8.0, 8.0));
    let quad = solid(all, Color32::WHITE, rect(1.1, 1.0, 5.0, 4.4));
    let frame = paint(&mut raster(), &[quad], 2.0);
    assert_rect(&frame, [2, 2, 10, 9], 0x00FF_FFFF);
}

#[test]
fn clear_primitive_blackens_its_rect() {
    let all = rect(0.0, 0.0, 16.0, 16.0);
    let clear = ClippedPrimitive {
        clip_rect: all,
        primitive: Primitive::Clear(all),
    };
    let quad = solid(corners(all), Color32::WHITE, all);
    let frame = paint(&mut raster(), &[quad, clear], 1.0);
    assert!(frame.iter().all(|&p| p == 0));
}

#[test]
fn bad_input_is_skipped_without_panicking() {
    let all = corners(rect(0.0, 0.0, 8.0, 8.0));
    let vertices = all.map(|p| vertex(p, WHITE_UV, Color32::WHITE)).to_vec();
    let bad_indices = mesh(vertices, vec![0, 1, 99, 7, 8, 9, 0], Rect::EVERYTHING);
    let wild = [
        pos2(f32::NAN, 0.0),
        pos2(f32::INFINITY, 0.0),
        pos2(1e30, 1e30),
        pos2(-1e30, 5.0),
    ];
    let wild = solid(wild, Color32::WHITE, Rect::NAN);
    let huge = solid(
        corners(rect(-9e5, -9e5, 9e5, 9e5)),
        Color32::WHITE,
        Rect::EVERYTHING,
    );
    let mut raster = raster();
    assert!(
        paint(&mut raster, &[bad_indices, wild], 1.0)
            .iter()
            .all(|&p| p == 0)
    );
    paint(&mut raster, std::slice::from_ref(&huge), 1.0);
    // Frame shorter than, or inconsistent with, the stated size.
    raster.paint(std::slice::from_ref(&huge), 1.0, &mut [0; 20], SIZE);
    raster.paint(std::slice::from_ref(&huge), 1.0, &mut [], [0, 0]);
    raster.paint(&[huge], 1.0, &mut [0; 4], [usize::MAX, usize::MAX]);
}
