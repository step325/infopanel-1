//! In-memory frames for the USB panels: the pixel formats they take, software
//! brightness, display masks, rotation, changed rectangles and JPEG encoding
//! under a byte limit.
//!
//! The renderer produces a [`Frame`] already fitted to the panel; the drivers only
//! transform it.

mod color;
mod convert;
mod diff;
mod dim;
mod error;
mod format;
mod frame;
mod jpeg;
mod overlay;
mod rect;
mod rotate;
mod uyvy;

pub use convert::Quantize;
pub use diff::{SectorGrid, changed_rects};
pub use dim::Dimming;
pub use error::FrameError;
pub use format::{AlphaType, PixelFormat};
pub use frame::Frame;
pub use jpeg::{
    ByteLimit, ChromaSubsampling, EncodedJpeg, JpegEncoder, JpegError, JpegSettings, QualityDrop,
    RustJpegEncoder, encode_within,
};
pub use rect::{Rect, Tiles};
pub use rotate::Rotation;
