//! The red Uninstall button at the end of the settings, and its confirm step.

use std::env;

use egui::{
    self, Align, Color32, CornerRadius, Layout, RichText, Stroke, TextStyle, ViewportCommand,
    style::ScrollAnimation,
};

use super::{Launcher, theme::Palette};
use crate::{types::AppError, uninstall};

/// The same on every theme. The pale edge sets it off from warm backgrounds.
const RED: Color32 = Color32::from_rgb(185, 28, 28);
const EDGE: Color32 = Color32::from_rgb(255, 170, 170);

pub(super) struct Uninstaller {
    pub(super) confirming: bool,
    /// Set once it has worked; nothing else may act after that.
    pub(super) done: bool,
    pub(super) error: Option<AppError>,
    /// Something new appeared under the button and must be scrolled to.
    reveal: bool,
    /// Removes Blinkr; swapped out by tests so nothing is really removed.
    pub(super) run: fn() -> Result<(), AppError>,
}

impl Default for Uninstaller {
    fn default() -> Self {
        Self {
            confirming: false,
            done: false,
            error: None,
            reveal: false,
            run: uninstall::run,
        }
    }
}

impl Launcher {
    /// The last item of the settings list. True once the user has confirmed.
    pub(super) fn draw_uninstall(&mut self, ui: &mut egui::Ui, palette: &Palette) -> bool {
        let mut confirmed = false;
        // Taken first, so it acts on the frame after it is set, when what is
        // to be shown has been drawn.
        let reveal = std::mem::take(&mut self.uninstaller.reveal);
        ui.add_space(16.0);
        // Recording a shortcut, started above, takes over from confirming.
        if self.recorder.active {
            self.uninstaller.confirming = false;
        }
        if self.uninstaller.confirming {
            draw_warning(ui, palette);
            ui.horizontal(|ui| {
                // At the far end from the first button, so a double click
                // cannot confirm.
                confirmed = red_button(ui, "Confirm uninstall");
                on_the_right(ui, |ui| {
                    if ui.button("Cancel").clicked() {
                        self.uninstaller.confirming = false;
                        ui.ctx().request_repaint();
                    }
                });
            });
        } else {
            ui.horizontal(|ui| {
                on_the_right(ui, |ui| {
                    if red_button(ui, "Uninstall Blinkr") {
                        self.close_prompts();
                        self.uninstaller.confirming = true;
                        self.uninstaller.reveal = true;
                        ui.ctx().request_repaint();
                    }
                });
            });
        }
        // Repeated here: the top of the page may be scrolled out of sight.
        if let Some(error) = &self.uninstaller.error {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
        if reveal {
            // At once: a moving target could end up under a second click.
            ui.scroll_to_cursor_animation(Some(Align::BOTTOM), ScrollAnimation::none());
            ui.ctx().request_repaint();
        }
        confirmed
    }

    pub(super) fn uninstall(&mut self, ctx: &egui::Context) {
        self.uninstaller.confirming = false;
        match (self.uninstaller.run)() {
            Ok(()) => {
                self.uninstaller.done = true;
                self.prefs.stop_saving();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Err(error) => {
                self.uninstaller.error = Some(error);
                self.uninstaller.reveal = true;
                ctx.request_repaint();
            }
        }
    }
}

/// Lays `add` out against the right edge of the row.
fn on_the_right(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

/// What confirming will remove.
fn draw_warning(ui: &mut egui::Ui, palette: &Palette) {
    let program = env::current_exe().map_or_else(
        |_| "the Blinkr program file".to_owned(),
        |path| path.display().to_string(),
    );
    ui.label(
        RichText::new("Uninstall Blinkr?")
            .text_style(TextStyle::Heading)
            .color(palette.accent),
    );
    ui.label("This removes:");
    ui.label("- the start-with-Windows entry, if it starts this copy");
    ui.label("- settings, recent apps and hidden apps in %APPDATA%\\blinkr");
    ui.label(format!("- {program}"));
    ui.label("Blinkr then quits.");
}

fn red_button(ui: &mut egui::Ui, label: &str) -> bool {
    let text = RichText::new(label).color(Color32::WHITE);
    let button = egui::Button::new(text)
        .fill(RED)
        .stroke(Stroke::new(1.0, EDGE))
        .corner_radius(CornerRadius::ZERO);
    ui.add(button).clicked()
}

#[cfg(test)]
mod tests {
    use egui::Rgba;

    use super::*;
    use crate::ui::theme::{self, THEMES};

    fn contrast(one: Color32, other: Color32) -> f32 {
        let luminance = |color| {
            let linear = Rgba::from(color);
            0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
        };
        let (one, other): (f32, f32) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn the_button_is_readable_and_stands_out_on_every_theme() {
        assert!(contrast(Color32::WHITE, RED) >= 4.5);
        for (choice, _) in THEMES {
            let palette = theme::palette(choice);
            for back in [palette.top, palette.bottom] {
                assert!(contrast(EDGE, back) >= 3.0, "{choice:?}");
            }
        }
    }
}
