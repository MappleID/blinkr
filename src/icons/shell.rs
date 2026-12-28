//! Asks the shell for a file's icon, without the shortcut arrow.

use std::{os::windows::ffi::OsStrExt, path::Path, ptr};

use windows_sys::Win32::UI::{
    Shell::{SHFILEINFOW, SHGFI_LARGEICON, SHGFI_SYSICONINDEX, SHGetFileInfoW},
    WindowsAndMessaging::{DestroyIcon, HICON},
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
    let mut info = SHFILEINFOW::default();
    // SAFETY: `wide` is NUL-terminated, and `info` is a writable SHFILEINFOW
    // whose exact size is passed.
    let images = unsafe {
        SHGetFileInfoW(
            wide.as_ptr(),
            0,
            ptr::from_mut(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX | SHGFI_LARGEICON,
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
