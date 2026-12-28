//! Converts an icon handle into unpremultiplied RGBA pixels.

use std::ptr;

use windows_sys::Win32::{
    Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDIBits, GetObjectW, HBITMAP, HDC,
    },
    UI::WindowsAndMessaging::{GetIconInfo, ICONINFO},
};

use super::shell::OwnedIcon;
use crate::types::{AppError, Icon};

/// Shell icons are at most this wide or tall.
const MAX_SIDE: i32 = 256;

/// A bitmap that is deleted when dropped.
struct Bitmap(HBITMAP);

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: the bitmap is owned by `self`, selected into no DC and
        // deleted only here.
        if !self.0.is_null() && unsafe { DeleteObject(self.0) } == 0 {
            eprintln!("icons: failed to release a bitmap");
        }
    }
}

/// A memory device context that is deleted when dropped.
struct MemoryDc(HDC);

impl MemoryDc {
    fn new() -> Result<Self, AppError> {
        // SAFETY: a null DC asks for one compatible with the screen.
        let dc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        if dc.is_null() {
            return Err(failed("no device context"));
        }
        Ok(Self(dc))
    }
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        // SAFETY: the DC came from CreateCompatibleDC and is deleted only here.
        if unsafe { DeleteDC(self.0) } == 0 {
            eprintln!("icons: failed to release a device context");
        }
    }
}

fn failed(what: &str) -> AppError {
    AppError::Icon(what.to_owned())
}

pub(super) fn to_rgba(icon: &OwnedIcon) -> Result<Icon, AppError> {
    let mut info = ICONINFO::default();
    // SAFETY: the icon handle is live and `info` is writable.
    if unsafe { GetIconInfo(icon.raw(), &mut info) } == 0 {
        return Err(failed("the icon cannot be inspected"));
    }
    // GetIconInfo hands over copies of both bitmaps, so both must be deleted.
    let color = Bitmap(info.hbmColor);
    let mask = Bitmap(info.hbmMask);
    if color.0.is_null() {
        return Err(failed("monochrome icons are not supported"));
    }

    let mut shape = BITMAP::default();
    // SAFETY: `color` is a live bitmap and `shape` is writable with the size passed.
    let written = unsafe {
        GetObjectW(
            color.0,
            size_of::<BITMAP>() as i32,
            ptr::from_mut(&mut shape).cast(),
        )
    };
    let (width, height) = (shape.bmWidth, shape.bmHeight);
    let sides = 1..=MAX_SIDE;
    if written == 0 || !sides.contains(&width) || !sides.contains(&height) {
        return Err(failed("the icon has no usable size"));
    }

    let dc = MemoryDc::new()?;
    let mut pixels = read_pixels(&dc, &color, width, height)?;
    // Icons older than 32-bit colour leave the alpha byte zero everywhere.
    let mask_pixels = if pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0) {
        Some(read_pixels(&dc, &mask, width, height)?)
    } else {
        None
    };
    convert(&mut pixels, mask_pixels.as_deref());
    Ok(Icon {
        width: width.unsigned_abs() as usize,
        height: height.unsigned_abs() as usize,
        rgba: pixels,
    })
}

/// The bitmap as 32-bit BGRA rows, top row first.
fn read_pixels(
    dc: &MemoryDc,
    bitmap: &Bitmap,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, AppError> {
    let mut format = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // Negative means top-down.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = vec![0u8; width.unsigned_abs() as usize * height.unsigned_abs() as usize * 4];
    // SAFETY: the DC and bitmap are live, and `pixels` holds exactly `height`
    // rows of `width` 32-bit pixels, which is what `format` requests. 32-bit
    // BI_RGB output writes no colour table past the header.
    let rows = unsafe {
        GetDIBits(
            dc.0,
            bitmap.0,
            0,
            height.unsigned_abs(),
            pixels.as_mut_ptr().cast(),
            &mut format,
            DIB_RGB_COLORS,
        )
    };
    if rows != height {
        return Err(failed("the icon pixels cannot be read"));
    }
    Ok(pixels)
}

/// Turns BGRA into RGBA; `mask` supplies the alpha of icons that have none.
/// White mask pixels are transparent.
fn convert(pixels: &mut [u8], mask: Option<&[u8]>) {
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    for pixel in pixels.iter_mut() {
        pixel.swap(0, 2);
    }
    if let Some(mask) = mask {
        for (pixel, masked) in pixels.iter_mut().zip(mask.as_chunks::<4>().0) {
            pixel[3] = if masked[0] == 0 { u8::MAX } else { 0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn reorders_channels_and_keeps_alpha() {
        let mut pixels = [1, 2, 3, 4];
        convert(&mut pixels, None);
        assert_eq!(pixels, [3, 2, 1, 4]);
    }

    #[test]
    fn takes_alpha_from_the_mask() {
        let mut pixels = [1, 2, 3, 0, 4, 5, 6, 0];
        convert(&mut pixels, Some(&[0, 0, 0, 0, 255, 255, 255, 0]));
        assert_eq!(pixels, [3, 2, 1, 255, 6, 5, 4, 0]);
    }
}
