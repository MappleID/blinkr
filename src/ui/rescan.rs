//! Looks for newly installed and removed apps without blocking the window.

use std::{
    collections::HashSet,
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use egui::Event;

use super::Launcher;
use crate::{
    scanner,
    types::{AppEntry, AppError},
};

type Scan = fn() -> Result<Vec<AppEntry>, AppError>;

pub(super) struct Rescan {
    /// Lists the installed apps; swapped out by tests.
    pub(super) scan: Scan,
    /// `Some` while a scan is running.
    running: Option<Receiver<Result<Vec<AppEntry>, AppError>>>,
    /// Why the last scan failed; the list it would have replaced is kept.
    pub(super) error: Option<AppError>,
}

impl Default for Rescan {
    fn default() -> Self {
        Self {
            scan: scanner::scan,
            running: None,
            error: None,
        }
    }
}

impl Rescan {
    /// Starts a scan in the background, unless one is already running.
    pub(super) fn start(&mut self, ctx: &egui::Context) {
        if self.running.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let (scan, repaint) = (self.scan, ctx.clone());
        let spawned = thread::Builder::new()
            .name("rescan".to_owned())
            .spawn(move || {
                if sender.send(scan()).is_err() {
                    eprintln!("app list dropped: the window is closed");
                }
                repaint.request_repaint();
            });
        match spawned {
            Ok(_) => self.running = Some(receiver),
            Err(error) => {
                self.error = Some(AppError::Ui(format!("cannot look for new apps: {error}")));
            }
        }
    }

    #[cfg(test)]
    pub(super) fn running(&self) -> bool {
        self.running.is_some()
    }

    /// The new list, once, when a scan has succeeded.
    pub(super) fn take(&mut self) -> Option<Vec<AppEntry>> {
        let result = match self.running.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err(AppError::Ui("looking for new apps stopped".to_owned()))
            }
            Ok(result) => result,
        };
        self.running = None;
        match result {
            Ok(apps) => {
                self.error = None;
                Some(apps)
            }
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }
}

impl Launcher {
    /// Swaps in a finished scan, keeping the selection on the same app. Call
    /// before drawing: input that can act waits for a later pass, so it only
    /// ever acts on a list that has been on screen.
    pub(super) fn apply_rescan(&mut self, ctx: &egui::Context) {
        let (acting, held) = ctx.input(|i| (i.events.iter().any(acts), i.pointer.any_down()));
        if acting && self.rescan.running.is_some() {
            ctx.request_repaint();
        }
        if acting || held {
            return;
        }
        let Some(apps) = self.rescan.take() else {
            return;
        };
        // Also repaints away an earlier scan's error.
        ctx.request_repaint();
        if apps == self.apps {
            return;
        }
        // The first row stays the first row; any other follows its app.
        let selected = (self.selected > 0)
            .then(|| self.selected_app().map(|app| app.path.clone()))
            .flatten();
        let added = new_paths(&self.apps, &apps);
        self.apps = apps;
        self.icons.retain(&self.apps);
        self.icons.load(ctx, added);
        self.refresh();
        let found = selected.and_then(|path| {
            self.results
                .iter()
                .position(|&index| self.apps.get(index).is_some_and(|app| app.path == path))
        });
        match found {
            Some(row) if row != self.selected => {
                self.selected = row;
                self.scroll_to_selected = true;
            }
            Some(_) => {}
            // Removed, or pushed past the search limit: never its neighbour.
            None => self.select_first(),
        }
    }
}

/// Whether the event can launch or select something.
fn acts(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { pressed: true, .. }
            | Event::PointerButton { .. }
            | Event::AccessKitActionRequest(_)
    )
}

/// The paths in `new` that `old` did not have.
fn new_paths(old: &[AppEntry], new: &[AppEntry]) -> Vec<PathBuf> {
    let known: HashSet<_> = old.iter().map(|app| &app.path).collect();
    new.iter()
        .filter(|app| !known.contains(&app.path))
        .map(|app| app.path.clone())
        .collect()
}

#[cfg(test)]
mod tests;
