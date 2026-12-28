use egui::epaint::ImageDelta;
use egui::{ClippedPrimitive, Color32, ColorImage, Rect, TextureOptions};

use super::*;

/// A glyph-like quad covering `to` pixels with the texels `from`.
fn textured(from: Rect, to: Rect) -> ClippedPrimitive {
    let uv = corners(rect(
        from.min.x / 4.0,
        from.min.y / 4.0,
        from.max.x / 4.0,
        from.max.y / 4.0,
    ));
    let pos = corners(to);
    let vertices = std::array::from_fn::<_, 4, _>(|i| vertex(pos[i], uv[i], Color32::WHITE));
    mesh(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3], Rect::EVERYTHING)
}

#[test]
fn aligned_textured_quad_copies_texels() {
    let glyph = textured(rect(1.0, 1.0, 4.0, 3.0), rect(5.0, 6.0, 8.0, 8.0));
    let frame = paint(&mut raster(), &[glyph], 1.0);
    let gray = |v: u32| v * 0x0001_0101;
    assert_eq!(
        frame[6 * 16 + 5..6 * 16 + 8],
        [gray(50), gray(60), gray(70)]
    );
    assert_eq!(
        frame[7 * 16 + 5..7 * 16 + 8],
        [gray(90), gray(100), gray(110)]
    );
    assert_eq!(frame.iter().filter(|&&p| p != 0).count(), 6);
}

#[test]
fn scaled_textured_quad_is_bilinear_and_clamped() {
    // Two texels stretched over four pixels.
    let icon = textured(rect(1.0, 0.0, 3.0, 1.0), rect(0.0, 0.0, 4.0, 1.0));
    let frame = paint(&mut raster(), &[icon], 1.0);
    let grays: Vec<u32> = frame[..4].iter().map(|p| p & 0xFF).collect();
    // Texel centers hold 255, 10, 20 and 30; samples at 0.75, 1.25, 1.75, 2.25.
    assert_eq!(grays, [71, 13, 18, 23]);

    let edge = textured(rect(2.0, 3.0, 4.0, 4.0), rect(0.0, 0.0, 8.0, 1.0));
    let frame = paint(&mut raster(), &[edge], 1.0);
    assert_eq!(frame[7] & 0xFF, 150, "clamped to the last texel");
}

#[test]
fn texture_patches_and_freeing() {
    let mut raster = raster();
    let white = ColorImage::filled([2, 1], Color32::WHITE);
    let patch = ImageDelta::partial([1, 1], white.clone(), TextureOptions::LINEAR);
    set(&mut raster, patch);
    // Does not fit: ignored.
    let outside = ImageDelta::partial([3, 3], white, TextureOptions::LINEAR);
    set(&mut raster, outside);

    let glyph = textured(rect(0.0, 1.0, 4.0, 2.0), rect(0.0, 0.0, 4.0, 1.0));
    let frame = paint(&mut raster, std::slice::from_ref(&glyph), 1.0);
    assert_eq!(
        frame[..4],
        [0x0028_2828, 0x00FF_FFFF, 0x00FF_FFFF, 0x0046_4646]
    );

    let mut delta = egui::TexturesDelta::default();
    delta.free(ID);
    raster.free_textures(&delta);
    delta.clear();
    assert!(paint(&mut raster, &[glyph], 1.0).iter().all(|&p| p == 0));
}
