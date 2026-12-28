//! The colours of each theme.

use eframe::egui::Color32;

use super::Palette;
use crate::types::Theme;

const fn rgb(red: u8, green: u8, blue: u8) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

pub(in crate::ui) const fn palette(theme: Theme) -> Palette {
    match theme {
        // Green phosphor terminal.
        Theme::Matrix => Palette {
            top: rgb(3, 10, 4),
            bottom: rgb(3, 10, 4),
            panel: rgb(8, 22, 11),
            outline: rgb(40, 140, 70),
            text: rgb(150, 255, 170),
            dim: rgb(90, 180, 110),
            accent: rgb(60, 255, 110),
            on_accent: rgb(0, 20, 5),
        },
        // Amber CRT.
        Theme::Amber => Palette {
            top: rgb(14, 9, 2),
            bottom: rgb(14, 9, 2),
            panel: rgb(30, 20, 5),
            outline: rgb(160, 105, 20),
            text: rgb(255, 200, 100),
            dim: rgb(200, 145, 60),
            accent: rgb(255, 176, 0),
            on_accent: rgb(25, 15, 0),
        },
        Theme::Ice => Palette {
            top: rgb(6, 16, 28),
            bottom: rgb(6, 16, 28),
            panel: rgb(12, 30, 48),
            outline: rgb(60, 130, 170),
            text: rgb(220, 245, 255),
            dim: rgb(135, 180, 205),
            accent: rgb(90, 220, 255),
            on_accent: rgb(0, 25, 40),
        },
        Theme::Graphite => Palette {
            top: rgb(24, 25, 28),
            bottom: rgb(24, 25, 28),
            panel: rgb(37, 39, 44),
            outline: rgb(100, 105, 115),
            text: rgb(232, 234, 238),
            dim: rgb(160, 165, 175),
            accent: rgb(190, 200, 215),
            on_accent: rgb(15, 17, 20),
        },
        Theme::Synthwave => Palette {
            top: rgb(30, 8, 62),
            bottom: rgb(105, 14, 94),
            panel: rgb(24, 8, 45),
            outline: rgb(190, 80, 200),
            text: rgb(250, 236, 255),
            dim: rgb(215, 180, 230),
            accent: rgb(255, 110, 220),
            on_accent: rgb(40, 0, 35),
        },
        Theme::Sunset => Palette {
            top: rgb(45, 14, 58),
            bottom: rgb(110, 36, 24),
            panel: rgb(36, 14, 28),
            outline: rgb(215, 120, 80),
            text: rgb(255, 240, 228),
            dim: rgb(240, 195, 170),
            accent: rgb(255, 170, 80),
            on_accent: rgb(45, 15, 0),
        },
        Theme::Ocean => Palette {
            top: rgb(4, 18, 45),
            bottom: rgb(0, 74, 88),
            panel: rgb(5, 28, 48),
            outline: rgb(50, 150, 165),
            text: rgb(230, 250, 255),
            dim: rgb(160, 210, 220),
            accent: rgb(70, 230, 210),
            on_accent: rgb(0, 35, 32),
        },
    }
}
