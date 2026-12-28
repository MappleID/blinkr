//! The settings being edited, the startup option and their errors.

use super::{fonts, theme};
use crate::{
    autostart, settings,
    types::{AppError, FontChoice, Settings, Theme},
};

pub(super) struct Preferences {
    pub(super) settings: Settings,
    /// The last value handed to `save`, so a failure is not retried per frame.
    written: Settings,
    save: fn(&Settings) -> Result<(), AppError>,
    applied_font: Option<FontChoice>,
    applied_size: Option<u8>,
    applied_theme: Option<Theme>,
    /// `None` when the current state could not be read.
    autostart: Option<bool>,
    load_error: Option<AppError>,
    save_error: Option<AppError>,
    font_error: Option<AppError>,
    autostart_read_error: Option<AppError>,
    autostart_write_error: Option<AppError>,
}

impl Preferences {
    pub(super) fn load() -> Self {
        let mut preferences = match settings::load() {
            Ok(settings) => Self::with(settings, None),
            Err(error) => Self::with(Settings::default(), Some(error)),
        };
        preferences.refresh_autostart();
        preferences
    }

    fn with(settings: Settings, load_error: Option<AppError>) -> Self {
        Self {
            written: settings.clone(),
            settings,
            save: settings::save,
            applied_font: None,
            applied_size: None,
            applied_theme: None,
            autostart: None,
            load_error,
            save_error: None,
            font_error: None,
            autostart_read_error: None,
            autostart_write_error: None,
        }
    }

    /// Preferences that never reach the disk.
    #[cfg(test)]
    pub(super) fn in_memory(settings: Settings) -> Self {
        Self {
            save: |_| Ok(()),
            ..Self::with(settings, None)
        }
    }

    /// Pushes changed fonts, size and theme to egui; true if anything changed.
    pub(super) fn apply(&mut self, ctx: &egui::Context) -> bool {
        let font = self.settings.font;
        let size = self.settings.font_size;
        let font_changed = self.applied_font != Some(font);
        if font_changed {
            self.applied_font = Some(font);
            let (definitions, error) = fonts::load(font);
            self.font_error = error;
            ctx.set_fonts(definitions);
        }
        let size_changed = self.applied_size != Some(size);
        if size_changed {
            self.applied_size = Some(size);
            ctx.all_styles_mut(|style| fonts::resize(style, size));
        }
        let theme = self.settings.theme;
        let theme_changed = self.applied_theme != Some(theme);
        if theme_changed {
            self.applied_theme = Some(theme);
            theme::apply(ctx, theme);
        }
        font_changed || size_changed || theme_changed
    }

    /// Nothing is written from now on, so uninstalling stays uninstalled.
    pub(super) fn stop_saving(&mut self) {
        self.save = |_| Ok(());
    }

    pub(super) fn save_if_changed(&mut self) {
        if self.settings == self.written {
            return;
        }
        self.written = self.settings.clone();
        match (self.save)(&self.settings) {
            Ok(()) => {
                self.save_error = None;
                // The unreadable file has now been replaced.
                self.load_error = None;
            }
            Err(error) => self.save_error = Some(error),
        }
    }

    pub(super) fn autostart(&self) -> Option<bool> {
        self.autostart
    }

    pub(super) fn refresh_autostart(&mut self) {
        match autostart::is_enabled() {
            Ok(enabled) => {
                self.autostart = Some(enabled);
                self.autostart_read_error = None;
            }
            Err(error) => {
                self.autostart = None;
                self.autostart_read_error = Some(error);
            }
        }
    }

    pub(super) fn set_autostart(&mut self, enabled: bool) {
        self.autostart_write_error = autostart::set_enabled(enabled).err();
        // Show what is really registered, whether or not that worked.
        self.refresh_autostart();
    }

    pub(super) fn save_error(&self) -> Option<&AppError> {
        self.save_error.as_ref()
    }

    pub(super) fn errors(&self) -> impl Iterator<Item = &AppError> {
        [
            &self.load_error,
            &self.save_error,
            &self.font_error,
            &self.autostart_read_error,
            &self.autostart_write_error,
        ]
        .into_iter()
        .filter_map(Option::as_ref)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_reports_only_changes() {
        let ctx = egui::Context::default();
        let mut preferences = Preferences::with(Settings::default(), None);
        assert!(preferences.apply(&ctx));
        assert!(!preferences.apply(&ctx));

        preferences.settings.theme = Theme::Ocean;
        assert!(preferences.apply(&ctx));
        assert!(!preferences.apply(&ctx));
        let fill = theme::palette(Theme::Ocean).top;
        for style in [egui::Theme::Dark, egui::Theme::Light] {
            assert_eq!(ctx.style_of(style).visuals.panel_fill, fill);
        }
    }
}
