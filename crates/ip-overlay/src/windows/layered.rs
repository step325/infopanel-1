//! One call of `UpdateLayeredWindow`: the place, the size and the pixels of a window.

use std::ptr;

use ip_platform::Rect;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION};
use windows_sys::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

use super::dib::Dib;
use super::setup::failed;
use crate::OverlayError;

/// Moves, sizes and draws a window in one call.
pub(super) fn draw(window: HWND, rect: Rect, bitmap: &Dib) -> Result<(), OverlayError> {
    let to = POINT {
        x: rect.x,
        y: rect.y,
    };
    let size = SIZE {
        cx: rect.width,
        cy: rect.height,
    };
    let from = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: u8::MAX,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    // SAFETY: the window is of this thread, the bitmap is selected in its context and
    // has the size given, and every pointer is to a local that outlives the call.
    let drawn = unsafe {
        UpdateLayeredWindow(
            window,
            ptr::null_mut(),
            &to,
            &size,
            bitmap.context(),
            &from,
            0,
            &blend,
            ULW_ALPHA,
        )
    };
    if drawn == 0 {
        return Err(failed("draw an overlay window"));
    }
    Ok(())
}
