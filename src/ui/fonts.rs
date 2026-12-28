//! Font families and text sizes for each preference.

use std::{env, fs, io, path::PathBuf, sync::Arc};

use eframe::egui::{FontData, FontDefinitions, FontFamily, FontId, FontTweak, Style, TextStyle};

use crate::types::{AppError, FontChoice};

const SEGOE: &str = "segoe-ui";

/// Every font with its label.
pub(super) const FONTS: [(FontChoice, &str); 7] = [
    (FontChoice::Standard, "Standard"),
    (FontChoice::Monospace, "Monospace"),
    (FontChoice::SegoeUi, "Segoe UI"),
    (FontChoice::ShareTechMono, "Share Tech Mono"),
    (FontChoice::Vt323, "VT323"),
    (FontChoice::Audiowide, "Audiowide"),
    (FontChoice::BubblegumSans, "Bubblegum Sans"),
];

/// A typeface built into the program.
struct Embedded {
    name: &'static str,
    bytes: &'static [u8],
    /// Evens out how large different faces look at the same point size.
    scale: f32,
}

fn embedded(choice: FontChoice) -> Option<Embedded> {
    let (name, bytes, scale): (_, &[u8], _) = match choice {
        FontChoice::ShareTechMono => (
            "share-tech-mono",
            include_bytes!("../../assets/fonts/ShareTechMono-Regular.ttf"),
            1.0,
        ),
        FontChoice::Vt323 => (
            "vt323",
            include_bytes!("../../assets/fonts/VT323-Regular.ttf"),
            1.25,
        ),
        FontChoice::Audiowide => (
            "audiowide",
            include_bytes!("../../assets/fonts/Audiowide-Regular.ttf"),
            0.9,
        ),
        FontChoice::BubblegumSans => (
            "bubblegum-sans",
            include_bytes!("../../assets/fonts/BubblegumSans-Regular.ttf"),
            1.2,
        ),
        FontChoice::Standard | FontChoice::Monospace | FontChoice::SegoeUi => return None,
    };
    Some(Embedded { name, bytes, scale })
}

/// Fonts for `choice`. If Segoe UI cannot be read the default fonts come back
/// together with the reason.
pub(super) fn load(choice: FontChoice) -> (FontDefinitions, Option<AppError>) {
    if choice != FontChoice::SegoeUi {
        return (definitions(choice, None), None);
    }
    match read_segoe() {
        Ok(bytes) => (definitions(choice, Some(bytes)), None),
        Err(error) => (definitions(choice, None), Some(error)),
    }
}

/// egui's fonts stay behind the chosen one as fallbacks for missing glyphs.
fn definitions(choice: FontChoice, segoe: Option<Vec<u8>>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    if let Some(face) = embedded(choice) {
        let data = FontData::from_static(face.bytes).tweak(FontTweak {
            scale: face.scale,
            ..FontTweak::default()
        });
        fonts.font_data.insert(face.name.to_owned(), Arc::new(data));
        // The display faces take over monospace text too, so the choice shows
        // throughout the terminal-styled window.
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            lead(&mut fonts, family, vec![face.name.to_owned()]);
        }
        return fonts;
    }
    let preferred = match (choice, segoe) {
        (FontChoice::Monospace, _) => fonts
            .families
            .get(&FontFamily::Monospace)
            .cloned()
            .unwrap_or_default(),
        (FontChoice::SegoeUi, Some(bytes)) => {
            fonts
                .font_data
                .insert(SEGOE.to_owned(), Arc::new(FontData::from_owned(bytes)));
            vec![SEGOE.to_owned()]
        }
        _ => return fonts,
    };
    lead(&mut fonts, FontFamily::Proportional, preferred);
    fonts
}

/// Puts `preferred` first in `family`, keeping the rest as fallbacks.
fn lead(fonts: &mut FontDefinitions, family: FontFamily, preferred: Vec<String>) {
    let names = fonts.families.entry(family).or_default();
    let fallbacks = std::mem::replace(names, preferred);
    for name in fallbacks {
        if !names.contains(&name) {
            names.push(name);
        }
    }
}

pub(super) fn resize(style: &mut Style, size: u8) {
    let body = f32::from(size);
    for (text_style, font) in &mut style.text_styles {
        let points = match text_style {
            TextStyle::Heading => body + 4.0,
            TextStyle::Small => body - 3.0,
            _ => body,
        };
        *font = FontId::new(points, font.family.clone());
    }
}

fn read_segoe() -> Result<Vec<u8>, AppError> {
    let Some(windows) = env::var_os("WINDIR") else {
        return Err(unreadable("WINDIR is not set".to_owned()));
    };
    let path = PathBuf::from(windows).join("Fonts").join("segoeui.ttf");
    fs::read(&path)
        .and_then(|bytes| {
            // egui panics on data it cannot parse.
            if is_font(&bytes) {
                Ok(bytes)
            } else {
                Err(io::Error::new(io::ErrorKind::InvalidData, "not a font"))
            }
        })
        .map_err(|error| unreadable(format!("{}: {error}", path.display())))
}

/// Runs both parsers egui uses, since egui panics when either rejects a font.
fn is_font(bytes: &[u8]) -> bool {
    let blob = harfrust::font::Blob::from(bytes.to_vec());
    harfrust::Font::new(blob, 0).is_some() && skrifa::FontRef::from_index(bytes, 0).is_ok()
}

fn unreadable(reason: String) -> AppError {
    AppError::Ui(format!(
        "could not load Segoe UI, using the default font ({reason})"
    ))
}

#[cfg(test)]
mod tests;
