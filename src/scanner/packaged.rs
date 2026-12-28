//! Store and packaged apps.

use std::{path::Path, path::PathBuf, thread};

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

/// The packaged apps of this user; empty, with a report, if they cannot be read.
pub(super) fn apps() -> Vec<AppEntry> {
    // A thread of its own, so that the caller's COM apartment is left alone.
    let worker = thread::Builder::new()
        .name("app-scanner".to_owned())
        .spawn(enumerate_with_com);
    match worker.map(thread::JoinHandle::join) {
        Ok(Ok(Ok(apps))) => return apps,
        Ok(Ok(Err(error))) => eprintln!("cannot list Store apps: {error}"),
        Ok(Err(_)) => eprintln!("cannot list Store apps: the scanner stopped"),
        Err(error) => eprintln!("cannot list Store apps: {error}"),
    }
    Vec::new()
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
