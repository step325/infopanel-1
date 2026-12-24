//! The bitmap a window is drawn from: top down 32 bit pixels the program writes, selected
//! in a memory device context that `UpdateLayeredWindow` reads.

use std::ffi::c_void;
use std::ptr;

use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};

use super::setup::failed;
use crate::OverlayError;

pub(super) struct Dib {
    context: HDC,
    bitmap: HBITMAP,
    /// What the context held before, to be put back.
    previous: HGDIOBJ,
    bits: *mut u8,
    length: usize,
    pub width: i32,
    pub height: i32,
}

impl Dib {
    /// A bitmap of a positive size.
    pub fn new(width: i32, height: i32) -> Result<Self, OverlayError> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative: the rows go from the top down, as those of a frame.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..BITMAPINFOHEADER::default()
            },
            ..BITMAPINFO::default()
        };
        // SAFETY: a null context asks for one like that of the screen.
        let context = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        if context.is_null() {
            return Err(failed("make a device context"));
        }
        let mut bits: *mut c_void = ptr::null_mut();
        // SAFETY: `info` describes the bitmap; `bits` receives the address of its pixels.
        let bitmap = unsafe {
            CreateDIBSection(
                context,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                ptr::null_mut(),
                0,
            )
        };
        if bitmap.is_null() || bits.is_null() {
            let error = failed("make the bitmap of a window");
            // SAFETY: the context made above, still unused.
            unsafe { DeleteDC(context) };
            return Err(error);
        }
        // SAFETY: both were just made.
        let previous = unsafe { SelectObject(context, bitmap) };
        Ok(Self {
            context,
            bitmap,
            previous,
            bits: bits.cast(),
            length: width as usize * height as usize * 4,
            width,
            height,
        })
    }

    pub fn context(&self) -> HDC {
        self.context
    }

    /// The pixels, four bytes each, rows without padding.
    pub fn pixels(&mut self) -> &mut [u8] {
        // SAFETY: `CreateDIBSection` gave `width * height` pixels of 32 bits at `bits`,
        // which live as long as the bitmap; GDI never draws on it, and the borrow of
        // `self` makes this the only reference.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.length) }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        // SAFETY: the objects made in `new`, freed once, the bitmap after it has left
        // the context.
        unsafe {
            SelectObject(self.context, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.context);
        }
    }
}
