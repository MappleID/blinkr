//! Timing of a launcher-like frame: `cargo test --release raster -- --ignored --nocapture`.

use std::time::Instant;

use egui::{Color32, RawInput, pos2, vec2};

use super::super::Raster;

#[test]
#[ignore = "timing, run in release"]
fn launcher_frame_time() {
    for ppp in [1.0, 1.5] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0));
        let input = || RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let mut raster = Raster::default();
        let mut primitives = Vec::new();
        // The first passes only settle layout and fill the font atlas.
        for _ in 0..3 {
            let output = ctx.run_ui(input(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    let mut query = String::from("search");
                    ui.text_edit_singleline(&mut query);
                    for row in 0..15 {
                        let text = format!("Application number {row} - Visual Studio Code");
                        let _ = ui.selectable_label(row == 2, text);
                    }
                });
            });
            raster.update_textures(&output.textures_delta);
            primitives = ctx.tessellate(output.shapes, output.pixels_per_point);
            output.textures_delta.clone().clear();
        }
        let size = [(600.0 * ppp) as usize, (400.0 * ppp) as usize];
        let mut frame = vec![0; size[0] * size[1]];
        let start = Instant::now();
        for _ in 0..500 {
            raster.paint(&primitives, ppp, &mut frame, size);
            std::hint::black_box(&mut frame);
        }
        println!("ppp {ppp}: {:?} per frame", start.elapsed() / 500);
        assert!(
            frame.contains(
                &Color32::from_gray(27)
                    .to_array()
                    .iter()
                    .take(3)
                    .fold(0, |rgb, &c| rgb << 8 | u32::from(c))
            )
        );
    }
}
