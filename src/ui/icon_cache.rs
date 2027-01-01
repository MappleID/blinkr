//! App icons as textures, filled in as the background loader delivers them.
//! Kept in memory only.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, TryRecvError},
};

use egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::{
    icons::{self, Loaded},
    types::{AppEntry, AppError, Icon},
};

#[derive(Default)]
pub(super) struct IconCache {
    /// `None` before the loader starts and after it finishes.
    receiver: Option<Receiver<Loaded>>,
    textures: HashMap<PathBuf, TextureHandle>,
    /// Asked for while the loader was still busy.
    waiting: Vec<PathBuf>,
    pub(super) error: Option<AppError>,
    /// Icons that could not be read; their rows keep the placeholder.
    failed: usize,
    last_failure: Option<AppError>,
}

impl IconCache {
    /// Loads `paths` in order, after any already on their way.
    pub(super) fn load(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        self.waiting.extend(paths);
        self.start_waiting(ctx);
    }

    /// Lets go of the icons of apps that are no longer listed.
    pub(super) fn retain(&mut self, apps: &[AppEntry]) {
        let listed: HashSet<_> = apps.iter().map(|app| &app.path).collect();
        self.textures.retain(|path, _| listed.contains(path));
        self.waiting.retain(|path| listed.contains(path));
    }

    fn start_waiting(&mut self, ctx: &egui::Context) {
        if self.receiver.is_some() || self.waiting.is_empty() {
            return;
        }
        let paths = std::mem::take(&mut self.waiting);
        let repaint = ctx.clone();
        match icons::spawn_loader(paths, move || repaint.request_repaint()) {
            Ok(receiver) => self.receiver = Some(receiver),
            Err(error) => self.error = Some(error),
        }
    }

    /// Uploads every icon that has arrived, without waiting for more.
    pub(super) fn drain(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        loop {
            match receiver.try_recv() {
                Ok((path, icon)) => {
                    match icon.and_then(|icon| image(&icon, ctx.input(|i| i.max_texture_side))) {
                        Ok(image) => {
                            let name = path.to_string_lossy().into_owned();
                            let texture = ctx.load_texture(name, image, TextureOptions::LINEAR);
                            self.textures.insert(path, texture);
                        }
                        Err(error) => {
                            self.failed = self.failed.saturating_add(1);
                            self.last_failure = Some(error);
                        }
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        self.receiver = None;
        self.start_waiting(ctx);
    }

    /// A note for the settings page when some icons could not be read.
    pub(super) fn failure_note(&self) -> Option<String> {
        self.last_failure
            .as_ref()
            .map(|error| format!("{} app icons unavailable. Last: {error}", self.failed))
    }

    pub(super) fn get(&self, path: &Path) -> Option<&TextureHandle> {
        self.textures.get(path)
    }
}

/// egui panics on a wrong length or an oversized texture, so check both first.
fn image(icon: &Icon, max_side: usize) -> Result<ColorImage, AppError> {
    let Icon {
        width,
        height,
        ref rgba,
    } = *icon;
    let length = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4));
    let sides = 1..=max_side;
    if !sides.contains(&width) || !sides.contains(&height) || length != Some(rgba.len()) {
        return Err(AppError::Icon(format!(
            "unusable {width}x{height} image of {} bytes",
            rgba.len()
        )));
    }
    Ok(ColorImage::from_rgba_unmultiplied([width, height], rgba))
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn icon(width: usize, bytes: usize) -> Icon {
        Icon {
            width,
            height: width,
            rgba: vec![255; bytes],
        }
    }

    #[test]
    fn drains_good_icons_reports_bad_ones_and_drops_a_finished_loader() {
        let ctx = egui::Context::default();
        let (sender, receiver) = mpsc::channel();
        let mut cache = IconCache {
            receiver: Some(receiver),
            ..IconCache::default()
        };
        sender.send(("good".into(), Ok(icon(2, 16)))).unwrap();
        cache.drain(&ctx);
        assert!(cache.get(Path::new("good")).is_some());
        assert!(cache.receiver.is_some() && cache.error.is_none());

        sender.send(("short".into(), Ok(icon(2, 15)))).unwrap();
        sender.send(("empty".into(), Ok(icon(0, 0)))).unwrap();
        drop(sender);
        cache.drain(&ctx);
        assert!(cache.get(Path::new("short")).is_none());
        assert!(cache.get(Path::new("empty")).is_none());
        assert!(matches!(cache.last_failure, Some(AppError::Icon(_))));
        assert_eq!(cache.failed, 2);
        assert!(cache.failure_note().is_some());
        assert!(cache.receiver.is_none());
    }

    #[test]
    fn new_paths_wait_for_a_busy_loader_and_unlisted_icons_are_dropped() {
        let ctx = egui::Context::default();
        let (sender, receiver) = mpsc::channel();
        let mut cache = IconCache {
            receiver: Some(receiver),
            ..IconCache::default()
        };
        let listed = [AppEntry {
            name: "new".to_owned(),
            path: "new".into(),
        }];
        sender.send(("old".into(), Ok(icon(2, 16)))).unwrap();
        cache.load(&ctx, vec!["new".into(), "gone".into()]);
        cache.drain(&ctx);
        cache.retain(&listed);
        assert!(cache.get(Path::new("old")).is_none());
        assert_eq!(cache.waiting, [PathBuf::from("new")]);
        drop(sender);
        cache.drain(&ctx);
        assert!(cache.waiting.is_empty() && cache.receiver.is_some());
    }
}
