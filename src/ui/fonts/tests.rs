use eframe::egui::{Context, RawInput};

use super::*;

fn proportional(fonts: &FontDefinitions) -> Vec<String> {
    fonts.families[&FontFamily::Proportional].clone()
}

#[test]
fn chosen_font_leads_and_defaults_remain() {
    let standard = proportional(&FontDefinitions::default());
    let segoe = proportional(&definitions(FontChoice::SegoeUi, Some(vec![0])));
    assert_eq!(segoe.first().map(String::as_str), Some(SEGOE));
    assert!(standard.iter().all(|name| segoe.contains(name)));

    let mono = proportional(&definitions(FontChoice::Monospace, None));
    assert_eq!(mono.first().map(String::as_str), Some("Hack"));
    assert!(standard.iter().all(|name| mono.contains(name)));
}

#[test]
fn missing_segoe_keeps_the_default() {
    assert_eq!(
        proportional(&definitions(FontChoice::SegoeUi, None)),
        proportional(&FontDefinitions::default())
    );
}

#[test]
fn sizes_follow_the_setting() {
    let mut style = Style::default();
    resize(&mut style, 22);
    let size = |name| style.text_styles.get(&name).map(|font| font.size);
    assert_eq!(size(TextStyle::Body), Some(22.0));
    assert_eq!(size(TextStyle::Button), Some(22.0));
    assert_eq!(size(TextStyle::Heading), Some(26.0));
}

#[test]
fn only_font_files_are_accepted() {
    let real: &[u8] = include_bytes!("../../../assets/fonts/ShareTechMono-Regular.ttf");
    assert!(is_font(real));
    // A valid header alone would still make egui panic.
    assert!(!is_font(&[0, 1, 0, 0, 9]));
    assert!(!is_font(b"OTTO...."));
    assert!(!is_font(b""));
    assert!(!is_font(b"garbage"));
}

#[test]
fn every_choice_is_labelled_once() {
    for (index, (choice, label)) in FONTS.iter().enumerate() {
        assert!(!label.is_empty());
        assert!(
            FONTS
                .iter()
                .skip(index + 1)
                .all(|(other, _)| other != choice)
        );
    }
}

#[test]
fn embedded_fonts_lead_both_families() {
    for (choice, _) in FONTS {
        let Some(face) = embedded(choice) else {
            continue;
        };
        assert!(is_font(face.bytes));
        let fonts = definitions(choice, None);
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let names = &fonts.families[&family];
            assert_eq!(names.first().map(String::as_str), Some(face.name));
            let defaults = &FontDefinitions::default().families[&family];
            assert!(defaults.iter().all(|name| names.contains(name)));
        }
    }
}

#[test]
fn every_choice_lays_out_text() {
    let ctx = Context::default();
    for (choice, _) in FONTS {
        let (fonts, _) = load(choice);
        ctx.set_fonts(fonts);
        let mut width = 0.0;
        ctx.run_ui(RawInput::default(), |ui| {
            width = ui.label("Launcher > 0123").rect.width();
            ui.monospace("C:\\> dir \u{2699}");
            ui.heading("Settings");
        })
        .drop_without_applying_deltas();
        assert!(width > 0.0, "{choice:?}");
    }
}

#[test]
fn accepted_damaged_fonts_do_not_panic_egui() {
    let real: &[u8] = include_bytes!("../../../assets/fonts/ShareTechMono-Regular.ttf");
    for length in (0..real.len()).step_by(97) {
        let bytes = &real[..length];
        if !is_font(bytes) {
            continue;
        }
        let ctx = eframe::egui::Context::default();
        ctx.set_fonts(definitions(FontChoice::SegoeUi, Some(bytes.to_vec())));
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.label("Launcher 123");
        });
        output.textures_delta.clear();
    }
}
