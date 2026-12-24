//! Errors of the frame operations.

use crate::{PixelFormat, Rect};

/// Why a frame could not be built or transformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    /// A side is zero, or the picture is larger than any panel could take.
    #[error("invalid frame size {width}x{height}")]
    Dimensions {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
    },
    /// The buffer does not hold exactly width x height pixels.
    #[error("frame buffer of {actual} bytes, {expected} expected")]
    BufferLength {
        /// Bytes needed by the declared size and format.
        expected: usize,
        /// Bytes received.
        actual: usize,
    },
    /// UYVY stores pixels in pairs.
    #[error("UYVY needs an even width, got {0}")]
    OddWidth(u32),
    /// The operation does not work on this pixel format.
    #[error("operation not supported on {0:?} frames")]
    Unsupported(PixelFormat),
    /// The operation needs an opaque frame.
    #[error("operation needs an opaque frame")]
    NotOpaque,
    /// A picture drawn over another needs premultiplied alpha.
    #[error("overlay needs a premultiplied frame")]
    NotPremultiplied,
    /// The frame was not fitted to the panel.
    #[error("frame of {actual:?} pixels, {expected:?} expected")]
    Size {
        /// Width and height the panel takes.
        expected: (u32, u32),
        /// Width and height of the frame.
        actual: (u32, u32),
    },
    /// The rectangle does not lie inside the frame (on pixel pairs for UYVY).
    #[error("rectangle {0:?} is outside the frame")]
    OutOfBounds(Rect),
    /// The two frames differ in size or format.
    #[error("frames of different size or format cannot be compared")]
    Mismatch,
    /// A sector side is zero.
    #[error("sector sides must be at least one pixel")]
    EmptySector,
}
