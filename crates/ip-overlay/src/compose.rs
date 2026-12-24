//! The bitmap of a window, as `UpdateLayeredWindow` takes it.

use ip_frame::{AlphaType, Frame, PixelFormat};

use crate::OverlayError;

/// Fills `out`, `width` by `height` pixels of premultiplied BGRA with rows top down, with
/// `frame` drawn from the corner. What the frame does not cover is transparent, what does
/// not fit is cut: the original keeps the picture at the size of the profile while the
/// border is dragged.
pub fn compose(frame: &Frame, width: u32, height: u32, out: &mut [u8]) -> Result<(), OverlayError> {
    let swapped = match frame.format() {
        PixelFormat::Bgra8888 => false,
        PixelFormat::Rgba8888 => true,
        other => return Err(OverlayError::Format(other)),
    };
    let row = width as usize * 4;
    let expected = row.saturating_mul(height as usize);
    if out.len() != expected {
        let actual = out.len();
        return Err(OverlayError::Buffer { expected, actual });
    }
    out.fill(0);
    if row == 0 {
        return Ok(());
    }
    let opaque = frame.alpha() == AlphaType::Opaque;
    let rows = out.chunks_exact_mut(row);
    for (to, from) in rows.zip(frame.data().chunks_exact(frame.stride())) {
        let shared = to.len().min(from.len());
        to[..shared].copy_from_slice(&from[..shared]);
        if swapped || opaque {
            for pixel in to[..shared].as_chunks_mut::<4>().0 {
                if swapped {
                    pixel.swap(0, 2);
                }
                if opaque {
                    pixel[3] = u8::MAX;
                }
            }
        }
    }
    Ok(())
}
