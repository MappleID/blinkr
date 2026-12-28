//! Asks the shell for a file's icon, without the shortcut arrow.

use std::{os::windows::ffi::OsStrExt, path::Path, ptr};

use windows_sys::Win32::{
    System::Com::CoTaskMemFree,
    UI::{
        Shell::{
            Common::ITEMIDLIST, SHFILEINFOW, SHGFI_LARGEICON, SHGFI_PIDL, SHGFI_SYSICONINDEX,
            SHGetFileInfoW, SHParseDisplayName,
        },
        WindowsAndMessaging::{DestroyIcon, HICON},
    },
};

use crate::types::AppError;

// Declared here because it is the only item needed from the common controls.
// SAFETY: the signature matches `ImageList_GetIcon` in commctrl.h: HIMAGELIST is
// pointer-sized, `int` and `UINT` are 32 bits, and it returns an HICON.
#[link(name = "comctl32")]
unsafe extern "system" {
    fn ImageList_GetIcon(images: isize, index: i32, flags: u32) -> HICON;
}

const ILD_TRANSPARENT: u32 = 1;

/// An icon handle that is destroyed when dropped.
pub(super) struct OwnedIcon(HICON);

impl OwnedIcon {
    /// The handle, valid for as long as `self` is.
    pub(super) fn raw(&self) -> HICON {
        self.0
    }
}

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        // SAFETY: the handle is non-null, owned by `self` and destroyed only here.
        if unsafe { DestroyIcon(self.0) } == 0 {
            eprintln!("icons: failed to release an icon");
        }
    }
}

/// A shell item ID list that is freed when dropped.
struct Pidl(*mut ITEMIDLIST);

impl Pidl {
    /// Parses a NUL-terminated shell name, such as one below `shell:AppsFolder`.
    fn parse(name: &[u16]) -> Result<Self, AppError> {
        if name.last() != Some(&0) {
            return Err(AppError::Icon("the name is not terminated".to_owned()));
        }
        let mut list = ptr::null_mut();
        // SAFETY: `name` ends in a NUL, `list` is writable, and the bind context
        // and attribute output are optional.
        let status = unsafe {
            SHParseDisplayName(
                name.as_ptr(),
                ptr::null_mut(),
                &mut list,
                0,
                ptr::null_mut(),
            )
        };
        if status < 0 || list.is_null() {
            return Err(AppError::Icon(format!(
                "the shell does not know it: {status:#010x}"
            )));
        }
        Ok(Self(list))
    }
}

impl Drop for Pidl {
    fn drop(&mut self) {
        // SAFETY: the list was allocated by the shell for `self` and is freed
        // only here.
        unsafe { CoTaskMemFree(self.0.cast()) }
    }
}

/// The large icon of `path`. COM must be initialised on the calling thread.
///
/// The icon is taken from the system image list by index, because asking
/// `SHGetFileInfoW` for a shortcut's icon directly adds the arrow overlay.
pub(super) fn icon_handle(path: &Path) -> Result<OwnedIcon, AppError> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(AppError::Icon("the path contains a NUL".to_owned()));
    }
    wide.push(0);
    // Shell names such as Store apps are not files, so they go in as ID lists.
    let is_shell_name = path.to_str().is_some_and(|path| path.starts_with("shell:"));
    let item = is_shell_name.then(|| Pidl::parse(&wide)).transpose()?;
    let (target, form) = match &item {
        Some(item) => (item.0.cast_const().cast(), SHGFI_PIDL),
        None => (wide.as_ptr(), 0),
    };
    let mut info = SHFILEINFOW::default();
    // SAFETY: `target` is either a NUL-terminated path or, with SHGFI_PIDL, a
    // live ID list, and both outlive the call. `info` is a writable SHFILEINFOW
    // whose exact size is passed.
    let images = unsafe {
        SHGetFileInfoW(
            target,
            0,
            ptr::from_mut(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX | SHGFI_LARGEICON | form,
        )
    };
    if images == 0 {
        return Err(AppError::Icon("the shell has no icon for it".to_owned()));
    }
    // SAFETY: `images` is the system image list the shell just returned, which
    // lives as long as the process; it is not destroyed here.
    let icon = unsafe { ImageList_GetIcon(images as isize, info.iIcon, ILD_TRANSPARENT) };
    if icon.is_null() {
        return Err(AppError::Icon("the icon could not be copied".to_owned()));
    }
    Ok(OwnedIcon(icon))
}
