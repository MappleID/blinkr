//! The launcher window: state, show/hide and launching.

mod actions;
mod app;
mod caret;
mod fonts;
mod gear;
mod hidden_apps;
mod history;
mod icon_cache;
mod input;
mod list;
mod listing;
mod preferences;
mod selection;
mod settings_view;
#[cfg(test)]
mod tests;
mod theme;
mod view;
mod widgets;

use eframe::egui::{self, ViewportCommand};

use crate::{
    autostart,
    focus::FocusWatch,
    hotkey::Hotkey,
    launcher,
    types::{AppEntry, AppError},
};
use caret::Blink;
use hidden_apps::HiddenApps;
use history::History;
use icon_cache::IconCache;
use preferences::Preferences;

const TITLE: &str = "Blinkr";
const ICON: &[u8] = include_bytes!("../assets/blinkr.png");
const SIZE: [f32; 2] = [600.0, 400.0];
const MAX_RESULTS: usize = 8;
/// Name of the search box, the only widget that takes keyboard focus.
const SEARCH_ID: &str = "search box";
/// Frames after a show on which focus is requested again if still missing.
const FOCUS_ATTEMPTS: u8 = 3;

/// Opens the launcher window and blocks until the user quits.
pub fn run(apps: Vec<AppEntry>) -> Result<(), AppError> {
    let icon = eframe::icon_data::from_png_bytes(ICON)
        .map_err(|error| AppError::Ui(format!("bad window icon: {error}")))?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_icon(icon)
            .with_inner_size(SIZE)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|cc| {
            let mut launcher = Launcher::new(
                apps,
                Hotkey::register(&cc.egui_ctx),
                Preferences::load(),
                History::load(),
                HiddenApps::load(),
            );
            let order = list::load_order(&launcher.apps, &launcher.history.paths);
            launcher.icons.start(&cc.egui_ctx, order);
            if autostart::launched_at_startup() {
                launcher.start_hidden();
            }
            launcher.prefs.apply(&cc.egui_ctx);
            Ok(Box::new(launcher))
        }),
    )
    .map_err(|error| AppError::Ui(error.to_string()))
}

/// Which page the window is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Search,
    Settings,
}

struct Launcher {
    apps: Vec<AppEntry>,
    /// Without a hotkey the window can never be hidden.
    hotkey: Result<Hotkey, AppError>,
    prefs: Preferences,
    history: History,
    /// Apps the user removed from All Apps.
    hidden: HiddenApps,
    icons: IconCache,
    /// Opens an app; swapped out by tests so nothing is really started.
    launch: fn(&AppEntry) -> Result<(), AppError>,
    blink: Blink,
    /// Gives the search box keyboard focus on the next frame.
    focus_box: bool,
    view: View,
    query: String,
    results: Vec<usize>,
    selected: usize,
    scroll_to_selected: bool,
    /// Jumps the list back to its start, for a new list.
    scroll_to_top: bool,
    launch_error: Option<AppError>,
    visible: bool,
    /// eframe shows the window after the first painted frame whatever the
    /// builder says, so a hidden start has to hide it from that frame.
    hide_on_first_frame: bool,
    just_shown: bool,
    focus_attempts: u8,
    /// Hides the window when the user clicks off it.
    focus_watch: FocusWatch,
}

impl Launcher {
    fn new(
        apps: Vec<AppEntry>,
        hotkey: Result<Hotkey, AppError>,
        prefs: Preferences,
        history: History,
        hidden: HiddenApps,
    ) -> Self {
        let mut launcher = Self {
            apps,
            hotkey,
            prefs,
            history,
            hidden,
            icons: IconCache::default(),
            launch: launcher::launch,
            blink: Blink::default(),
            focus_box: true,
            view: View::Search,
            query: String::new(),
            results: Vec::new(),
            selected: 0,
            scroll_to_selected: false,
            scroll_to_top: true,
            launch_error: None,
            visible: false,
            hide_on_first_frame: false,
            just_shown: false,
            focus_attempts: 0,
            focus_watch: FocusWatch::default(),
        };
        launcher.reset();
        launcher
    }

    /// Fresh state for a window that is (about to be) on screen.
    fn reset(&mut self) {
        self.show_search();
        self.query.clear();
        self.select_first();
        self.launch_error = None;
        self.visible = true;
        self.hide_on_first_frame = false;
        self.just_shown = true;
        self.focus_attempts = FOCUS_ATTEMPTS;
        self.focus_watch.reset();
        self.refresh();
    }

    /// Waits for Alt+Space before appearing. Stays visible without a hotkey,
    /// since nothing could bring the window back.
    fn start_hidden(&mut self) {
        if self.hotkey.is_ok() {
            self.visible = false;
            self.hide_on_first_frame = true;
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.reset();
        // A menu left open when the window hid must not come back with it.
        egui::Popup::close_all(ctx);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn hide(&mut self, ctx: &egui::Context) {
        self.prefs.save_if_changed();
        if self.hotkey.is_ok() {
            self.visible = false;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    /// Returns to the search page, ready for typing.
    fn show_search(&mut self) {
        self.view = View::Search;
        self.focus_box = true;
    }

    fn open_settings(&mut self) {
        self.prefs.refresh_autostart();
        self.view = View::Settings;
    }
}
