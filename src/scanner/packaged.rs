//! Store and packaged apps.

use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant, SystemTime},
};

use windows::{
    Win32::{
        System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
        },
        UI::Shell::{
            BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT,
            SHGetKnownFolderItem, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
        },
    },
    core::Result,
};

use crate::types::AppEntry;

/// The shell name of the folder that lists every installed app.
const PREFIX: &str = r"shell:AppsFolder\";

pub(super) fn is_packaged(path: &Path) -> bool {
    path.to_str().is_some_and(|path| path.starts_with(PREFIX))
}

/// Listing costs far more than the rest of a scan, so a list this old is
/// still used while nothing seems to have changed.
const MAX_AGE: Duration = Duration::from_secs(10 * 60);

static CACHE: Mutex<Cache> = Mutex::new(Cache {
    apps: Vec::new(),
    listed: None,
});

/// The last listing that worked.
struct Cache {
    apps: Vec<AppEntry>,
    /// When it was made, and what `changed_at` said just before.
    listed: Option<(Instant, Option<SystemTime>)>,
}

impl Cache {
    /// The kept list, made again first if `changed` differs or it is too old.
    /// A listing that fails keeps the list and is tried again next time.
    fn get(
        &mut self,
        changed: Option<SystemTime>,
        now: Instant,
        list: impl FnOnce() -> Option<Vec<AppEntry>>,
    ) -> Vec<AppEntry> {
        let fresh = self
            .listed
            .is_some_and(|(at, seen)| seen == changed && now.duration_since(at) < MAX_AGE);
        if !fresh && let Some(apps) = list() {
            self.apps = apps;
            self.listed = Some((now, changed));
        }
        self.apps.clone()
    }
}

/// The packaged apps of this user. Failures to read them are reported, and the
/// last list that could be read is given, so a rescan drops none of them.
pub(super) fn apps() -> Vec<AppEntry> {
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    cache.get(changed_at(), Instant::now(), list)
}

/// When a packaged app was last added or removed: each has a data folder here.
fn changed_at() -> Option<SystemTime> {
    let folder = PathBuf::from(env::var_os("LOCALAPPDATA")?).join("Packages");
    fs::metadata(folder)
        .and_then(|folder| folder.modified())
        .ok()
}

fn list() -> Option<Vec<AppEntry>> {
    // A thread of its own, so that the caller's COM apartment is left alone.
    let worker = thread::Builder::new()
        .name("app-scanner".to_owned())
        .spawn(enumerate_with_com);
    match worker.map(thread::JoinHandle::join) {
        Ok(Ok(Ok(apps))) => return Some(apps),
        Ok(Ok(Err(error))) => eprintln!("cannot list Store apps: {error}"),
        Ok(Err(_)) => eprintln!("cannot list Store apps: the scanner stopped"),
        Err(error) => eprintln!("cannot list Store apps: {error}"),
    }
    None
}

fn enumerate_with_com() -> Result<Vec<AppEntry>> {
    // SAFETY: the flags are valid COINIT values; success is balanced below.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.ok()?;
    let apps = enumerate();
    // SAFETY: COM was initialised above on this thread, and `enumerate` has
    // released every interface it made.
    unsafe { CoUninitialize() };
    apps
}

fn enumerate() -> Result<Vec<AppEntry>> {
    // SAFETY: COM is initialised on this thread, the GUID is static and no token
    // is passed.
    let folder: IShellItem =
        unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }?;
    // SAFETY: no bind context is needed and the handler GUID is static.
    let items: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems) }?;

    let mut apps = Vec::new();
    loop {
        let mut next = [None];
        // SAFETY: `next` is writable and its length is what is asked for.
        unsafe { items.Next(&mut next, None) }?;
        let [Some(item)] = next else {
            return Ok(apps);
        };
        match entry(&item) {
            Ok(app) => apps.extend(app),
            Err(error) => eprintln!("cannot read a Store app: {error}"),
        }
    }
}

/// `None` for classic programs, which the Start Menu scan already covers.
fn entry(item: &IShellItem) -> Result<Option<AppEntry>> {
    let id = display_name(item, SIGDN_PARENTRELATIVEPARSING)?;
    // Only a packaged app's model ID has the `family!app` form.
    if !id.contains('!') {
        return Ok(None);
    }
    let name = display_name(item, SIGDN_NORMALDISPLAY)?;
    Ok((!name.is_empty()).then(|| AppEntry {
        name,
        path: PathBuf::from(format!("{PREFIX}{id}")),
    }))
}

fn display_name(item: &IShellItem, form: SIGDN) -> Result<String> {
    // SAFETY: `item` is a live shell item. The returned string is owned by the
    // caller, and `take_string` frees it.
    let text = unsafe { item.GetDisplayName(form) }?;
    Ok(super::take_string(text).to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str) -> Vec<AppEntry> {
        vec![AppEntry {
            name: name.to_owned(),
            path: format!("{PREFIX}{name}!App").into(),
        }]
    }

    fn empty() -> Cache {
        Cache {
            apps: Vec::new(),
            listed: None,
        }
    }

    #[test]
    fn lists_again_only_after_a_change_or_when_old() {
        let mut cache = empty();
        let start = Instant::now();
        let (before, after) = (SystemTime::UNIX_EPOCH, SystemTime::now());
        let unused = || panic!("listed without reason");
        let changed = Some(before);
        assert_eq!(cache.get(changed, start, || Some(store("a"))), store("a"));
        let soon = start + MAX_AGE - Duration::from_secs(1);
        assert_eq!(cache.get(changed, soon, unused), store("a"));
        let changed = Some(after);
        assert_eq!(cache.get(changed, soon, || Some(store("b"))), store("b"));
        assert_eq!(cache.get(changed, soon, unused), store("b"));
        let old = soon + MAX_AGE;
        assert_eq!(cache.get(changed, old, || Some(store("c"))), store("c"));
    }

    #[test]
    fn a_failed_listing_keeps_the_previous_one_and_is_retried() {
        let mut cache = empty();
        let now = Instant::now();
        assert!(cache.get(None, now, || None).is_empty());
        assert_eq!(cache.get(None, now, || Some(store("a"))), store("a"));
        let changed = Some(SystemTime::now());
        assert_eq!(cache.get(changed, now, || None), store("a"));
        assert_eq!(cache.get(changed, now, || Some(store("b"))), store("b"));
        // One that works and finds nothing does empty the list.
        assert!(cache.get(None, now, || Some(Vec::new())).is_empty());
    }
}
