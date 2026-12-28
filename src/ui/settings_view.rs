//! Draws the settings page.

use egui::{self, Align, Layout, RichText, TextStyle};

use super::{
    Launcher,
    fonts::FONTS,
    gear::gear_button,
    theme::{self, Palette},
    view::{self, Action},
    widgets,
};
use crate::types::{
    MAX_FONT_SIZE, MAX_HEIGHT, MAX_WIDTH, MIN_FONT_SIZE, MIN_HEIGHT, MIN_WIDTH, Theme,
};

/// How far one press moves the window's width and height, in points.
const WIDTH_STEP: u16 = 40;
const HEIGHT_STEP: u16 = 20;

impl Launcher {
    pub(super) fn draw_settings(&mut self, ui: &mut egui::Ui) -> Action {
        let palette = theme::palette(self.prefs.settings.theme);
        let mut action = Action::None;
        ui.horizontal(|ui| {
            if widgets::button(ui, &palette, "< Back").clicked() {
                action = Action::CloseSettings;
            }
            ui.label(
                RichText::new("settings_")
                    .text_style(TextStyle::Heading)
                    .color(palette.accent),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if gear_button(ui, &palette, "Back to search") {
                    action = Action::CloseSettings;
                }
            });
        });
        let escape = if self.recorder.active || self.uninstaller.confirming {
            "cancel"
        } else {
            "back"
        };
        let mut keys = vec![("ESC", escape)];
        // Every key belongs to the recorder while it listens.
        if !self.recorder.active {
            keys.push(("CTRL+Q", "quit"));
        }
        view::footer(ui, &palette, &keys, None);
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                self.draw_errors(ui);
                self.draw_options(ui, &palette);
                if self.draw_window_options(ui, &palette) {
                    action = Action::EditLayout;
                }
                if self.draw_uninstall(ui, &palette) {
                    action = Action::Uninstall;
                }
            });
        action
    }

    fn draw_options(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let settings = &mut self.prefs.settings;
        widgets::section(ui, palette, "THEME");
        theme_chips(ui, palette, &mut settings.theme, true);
        theme_chips(ui, palette, &mut settings.theme, false);

        widgets::section(ui, palette, "FONT");
        ui.horizontal_wrapped(|ui| {
            for (choice, name) in FONTS {
                let selected = settings.font == choice;
                if widgets::chip(ui, palette, name, selected, None).clicked() {
                    settings.font = choice;
                }
            }
        });

        widgets::section(ui, palette, "TEXT SIZE");
        widgets::stepper(
            ui,
            palette,
            &mut settings.font_size,
            MIN_FONT_SIZE,
            MAX_FONT_SIZE,
        );

        widgets::section(ui, palette, "LIST");
        let extras = &mut settings.show_extras;
        let toggle = widgets::switch(ui, palette, extras, "Show uninstallers and help links");
        let mut list_changed = toggle.changed();
        let tools = &mut settings.hide_windows_tools;
        list_changed |= widgets::switch(ui, palette, tools, "Hide Windows tools").changed();
        list_changed |= self.draw_hidden(ui, palette);
        if let Some(note) = self.icons.failure_note() {
            ui.colored_label(palette.dim, note);
        }

        self.draw_hotkey(ui, palette);
        if list_changed {
            self.select_first();
            self.refresh();
        }

        widgets::section(ui, palette, "STARTUP");
        // Unknown state (the error is shown above) cannot be toggled.
        let known = self.prefs.autostart();
        let mut enabled = known.unwrap_or(false);
        let toggle = ui.add_enabled_ui(known.is_some(), |ui| {
            widgets::switch(ui, palette, &mut enabled, "Start when Windows starts")
        });
        if toggle.inner.changed() {
            self.prefs.set_autostart(enabled);
        }
    }
}

impl Launcher {
    /// The window's size, place and effects. True to start editing the layout.
    fn draw_window_options(&mut self, ui: &mut egui::Ui, palette: &Palette) -> bool {
        let settings = &mut self.prefs.settings;
        widgets::section(ui, palette, "WINDOW");
        let width = &mut settings.layout.width;
        let range = (MIN_WIDTH, MAX_WIDTH);
        widgets::size_stepper(ui, palette, "Width ", width, range, WIDTH_STEP);
        let height = &mut settings.layout.height;
        let range = (MIN_HEIGHT, MAX_HEIGHT);
        widgets::size_stepper(ui, palette, "Height", height, range, HEIGHT_STEP);
        let edit = widgets::button(ui, palette, "Edit layout").clicked();
        let blur = &mut settings.motion_blur;
        widgets::switch(ui, palette, blur, "Motion blur: softer, smoother scrolling");
        edit
    }

    /// How many apps are hidden, with a way back. True if they were restored.
    fn draw_hidden(&mut self, ui: &mut egui::Ui, palette: &Palette) -> bool {
        let count = self.hidden.paths.len();
        let mut restored = false;
        ui.horizontal_wrapped(|ui| {
            let noun = if count == 1 { "app" } else { "apps" };
            ui.label(format!("{count} hidden {noun}"));
            if count > 0 && widgets::button(ui, palette, "Restore all").clicked() {
                self.hidden.restore_all();
                restored = true;
            }
        });
        ui.colored_label(
            palette.dim,
            "Right-click an app under All Apps to hide it. Typing still finds it.",
        );
        restored
    }
}

/// The solid themes or the gradient ones, as chips with a colour preview.
fn theme_chips(ui: &mut egui::Ui, palette: &Palette, current: &mut Theme, solid: bool) {
    ui.horizontal_wrapped(|ui| {
        ui.label(if solid { "Colours  " } else { "Gradients" });
        for (choice, name) in theme::THEMES {
            let preview = theme::palette(choice);
            if (preview.top == preview.bottom) != solid {
                continue;
            }
            let selected = *current == choice;
            if widgets::chip(ui, palette, name, selected, Some(&preview)).clicked() {
                *current = choice;
            }
        }
    });
}
