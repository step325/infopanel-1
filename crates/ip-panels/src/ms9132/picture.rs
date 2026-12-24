//! The bytes of one picture: header, pixels, trailer (`MSD:371-406`).

use ip_frame::{Dimming, Frame, FrameError, PixelFormat};

use super::{Ms9132Kind, Ms9132Pixels};

/// Size of the blocks a picture leaves in.
pub(super) const CHUNK: usize = 65536;
const TRAILER: [u8; 8] = [0xff, 0xc0, 0, 0, 0, 0, 0, 0];
/// Set in the height of the DS339 only.
const DS339_FLAG: u16 = 0x8000;

fn header(kind: Ms9132Kind, width: u32, height: u32) -> [u8; 8] {
    // The modes are at most 600x1600.
    let flag = match kind {
        Ms9132Kind::Ds339 => DS339_FLAG,
        Ms9132Kind::Vmax46 => 0,
    };
    let [high, low] = (height as u16 | flag).to_be_bytes();
    // The width is rounded down: 376 says 23, and all 376 columns follow.
    [0xff, 0x00, 0, 0, 0, (width / 16) as u8, high, low]
}

/// Dims and converts an opaque RGBA frame and wraps it.
pub(super) fn message(
    frame: &Frame,
    kind: Ms9132Kind,
    pixels: Ms9132Pixels,
    brightness: u8,
) -> Result<Vec<u8>, FrameError> {
    let (dimming, format) = match pixels {
        Ms9132Pixels::Bgr888 => (kind.dimming(), PixelFormat::Bgr888),
        Ms9132Pixels::Uyvy => (Dimming::Shift8, PixelFormat::Uyvy),
    };
    let mut dimmed = frame.clone();
    dimmed.dim(dimming, brightness)?;
    let body = dimmed.convert(format)?;
    let head = header(kind, frame.width(), frame.height());
    Ok([&head, body.data(), &TRAILER].concat())
}
