//! The launcher window: state, show/hide and launching.

mod actions;
mod app;
mod caret;
mod fonts;
mod gear;
mod hidden_apps;
mod history;
mod hotkey_panel;
mod icon_cache;
mod input;
mod layout;
mod list;
mod listing;
mod motion;
mod preferences;
mod selection;
mod settings_view;
#[cfg(test)]
mod tests;
mod theme;
mod uninstall_panel;
mod view;
mod visibility;
mod widgets;

use crate::{
    autostart,
    focus::FocusWatch,
    hotkey::Hotkey,
    launcher,
    types::{AppEntry, AppError, Layout},
    window::{self, WindowSpec},
};
use caret::Blink;
use hidden_apps::HiddenApps;
use history::History;
use hotkey_panel::Recorder;
use icon_cache::IconCache;
use motion::Motion;
use preferences::Preferences;
use uninstall_panel::Uninstaller;

const TITLE: &str = "Blinkr";
const SIZE: [f32; 2] = [600.0, 400.0];
const MAX_RESULTS: usize = 8;
/// Name of the search box, the only widget that takes keyboard focus.
const SEARCH_ID: &str = "search box";
/// Frames after a show on which focus is requested again if still missing.
const FOCUS_ATTEMPTS: u8 = 3;

/// Opens the launcher window and blocks until the user quits.
pub fn run(apps: Vec<AppEntry>) -> Result<(), AppError> {
    let spec = WindowSpec {
        title: TITLE,
        size: SIZE,
    };
    window::run(spec, |ctx| {
        let prefs = Preferences::load();
        let hotkey = Hotkey::register(ctx, prefs.settings.hotkey);
        let mut launcher = Launcher::new(apps, hotkey, prefs, History::load(), HiddenApps::load());
        let order = list::load_order(&launcher.apps, &launcher.history.paths);
        launcher.icons.start(ctx, order);
        if autostart::launched_at_startup() {
            launcher.start_hidden();
        }
        launcher.prefs.apply(ctx);
        launcher
    })
}

/// Which page the window is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Search,
    Settings,
    /// Dragging the window about; holds the layout not yet confirmed.
    EditLayout(Layout),
}

struct Launcher {
    apps: Vec<AppEntry>,
    /// Without a working hotkey the window can never be hidden.
    hotkey: Hotkey,
    recorder: Recorder,
    uninstaller: Uninstaller,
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
    /// The window is shown after the first painted frame unless that frame
    /// hides it, which is how a hidden start works.
    hide_on_first_frame: bool,
    just_shown: bool,
    focus_attempts: u8,
    /// Hides the window when the user clicks off it.
    focus_watch: FocusWatch,
    motion: Motion,
}

impl Launcher {
    fn new(
        apps: Vec<AppEntry>,
        hotkey: Hotkey,
        prefs: Preferences,
        history: History,
        hidden: HiddenApps,
    ) -> Self {
        let mut launcher = Self {
            apps,
            hotkey,
            recorder: Recorder::default(),
            uninstaller: Uninstaller::default(),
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
            motion: Motion::default(),
        };
        launcher.reset();
        launcher
    }
}
