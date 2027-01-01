//! Pure list building: which apps show, and in what order.

use std::path::{Path, PathBuf};

use crate::{
    search,
    types::{AppEntry, ListMode},
};

/// What decides the contents of the list.
pub(super) struct Listing<'a> {
    pub(super) query: &'a str,
    pub(super) mode: ListMode,
    pub(super) show_extras: bool,
    /// Shortcut paths, most recently launched first.
    pub(super) recents: &'a [PathBuf],
    pub(super) hide_windows_tools: bool,
    /// Shortcut paths the user hid.
    pub(super) hidden: &'a [PathBuf],
}

/// How an app is classified.
pub(super) struct Filters {
    pub(super) is_extra: fn(&str) -> bool,
    pub(super) is_windows_tool: fn(&AppEntry) -> bool,
}

/// Indices into `apps`, in display order. A query searches every app and keeps
/// the best `limit`; without one the whole list for the mode is returned.
pub(super) fn build(
    apps: &[AppEntry],
    listing: &Listing<'_>,
    limit: usize,
    filters: &Filters,
) -> Vec<usize> {
    if !listing.query.is_empty() {
        return search::search(apps, listing.query, listing.recents, limit);
    }
    match listing.mode {
        // Only All Apps is filtered: a search and Recents reach everything.
        ListMode::All => alphabetical(apps, |app| {
            (listing.show_extras || !(filters.is_extra)(&app.name))
                && !(listing.hide_windows_tools && (filters.is_windows_tool)(app))
                && !listing.hidden.contains(&app.path)
        }),
        ListMode::Recents => recent(apps, listing.recents),
    }
}

/// Every path once: installed recents first, then the rest A-Z.
pub(super) fn load_order(apps: &[AppEntry], recents: &[PathBuf]) -> Vec<PathBuf> {
    let mut order = recent(apps, recents);
    let rest = alphabetical(apps, |app| !recents.contains(&app.path));
    order.extend(rest);
    order
        .into_iter()
        .filter_map(|index| apps.get(index))
        .map(|app| app.path.clone())
        .collect()
}

fn alphabetical(apps: &[AppEntry], keep: impl Fn(&AppEntry) -> bool) -> Vec<usize> {
    let mut kept: Vec<_> = apps
        .iter()
        .enumerate()
        .filter(|&(_, app)| keep(app))
        .map(|(index, app)| (app.name.to_lowercase(), index))
        .collect();
    kept.sort_unstable();
    kept.into_iter().map(|(_, index)| index).collect()
}

/// Recents that are still installed, newest first, without repeats.
fn recent(apps: &[AppEntry], recents: &[PathBuf]) -> Vec<usize> {
    let mut found = Vec::new();
    for path in recents {
        if let Some(index) = position(apps, path)
            && !found.contains(&index)
        {
            found.push(index);
        }
    }
    found
}

fn position(apps: &[AppEntry], path: &Path) -> Option<usize> {
    apps.iter().position(|app| app.path == path)
}

#[cfg(test)]
mod tests;
