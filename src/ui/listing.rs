//! What the list holds: rebuilding it and switching between tabs.

use super::{
    Launcher, MAX_RESULTS, list,
    list::{Filters, Listing},
    selection,
};
use crate::{calc, filter, types::ListMode};

impl Launcher {
    pub(super) fn refresh(&mut self) {
        let listing = Listing {
            query: &self.query,
            mode: self.prefs.settings.list_mode,
            show_extras: self.prefs.settings.show_extras,
            recents: &self.history.paths,
            hide_windows_tools: self.prefs.settings.hide_windows_tools,
            hidden: &self.hidden.paths,
        };
        let filters = Filters {
            is_extra: filter::is_extra,
            is_windows_tool: filter::is_windows_tool,
        };
        self.answer = calc::evaluate(&self.query);
        self.results = match self.answer {
            Some(_) => Vec::new(),
            None => list::build(&self.apps, &listing, MAX_RESULTS, &filters),
        };
        self.selected = selection::clamp(self.selected, self.results.len());
    }

    /// Puts the selection and the scroll back at the start of the list.
    pub(super) fn select_first(&mut self) {
        self.selected = 0;
        self.scroll_to_selected = false;
        self.scroll_to_top = true;
    }

    pub(super) fn set_list_mode(&mut self, mode: ListMode) {
        if self.prefs.settings.list_mode == mode {
            return;
        }
        self.prefs.settings.list_mode = mode;
        self.select_first();
        self.refresh();
    }

    pub(super) fn toggle_list_mode(&mut self) {
        self.set_list_mode(match self.prefs.settings.list_mode {
            ListMode::All => ListMode::Recents,
            ListMode::Recents => ListMode::All,
        });
    }
}
