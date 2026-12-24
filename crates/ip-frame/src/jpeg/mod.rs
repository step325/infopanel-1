//! JPEG encoding: the trait the drivers use and its pure Rust implementation.

mod budget;
mod encoder;

pub use budget::{ByteLimit, EncodedJpeg, QualityDrop, encode_within};
pub use encoder::RustJpegEncoder;

use crate::{Frame, PixelFormat};

/// Resolution of the two color difference planes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ChromaSubsampling {
    /// Halved in both directions: what Skia writes and the panels are known to take.
    #[default]
    Cs420,
    /// Halved horizontally.
    Cs422,
    /// Full resolution.
    Cs444,
}

/// Parameters of one encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpegSettings {
    /// 1 (smallest) to 100 (best); other values are clamped.
    pub quality: u8,
    /// Chroma subsampling.
    pub subsampling: ChromaSubsampling,
}

impl JpegSettings {
    /// The given quality with 4:2:0 subsampling.
    pub fn new(quality: u8) -> Self {
        let subsampling = ChromaSubsampling::default();
        Self {
            quality,
            subsampling,
        }
    }
}

/// Why no JPEG was produced.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JpegError {
    /// The frame must have one byte per color channel.
    #[error("cannot encode {0:?} frames as JPEG")]
    Unsupported(PixelFormat),
    /// JPEG sides are at most 65535 pixels.
    #[error("{width}x{height} is too large for a JPEG")]
    Dimensions {
        /// Frame width.
        width: u32,
        /// Frame height.
        height: u32,
    },
    /// The encoder itself failed.
    #[error("JPEG encoder: {0}")]
    Encoder(String),
    /// Even the lowest quality tried does not fit: the frame must not be sent.
    #[error("JPEG of {size} bytes at quality {quality} exceeds the limit of {max_bytes}")]
    TooLarge {
        /// The limit of the panel.
        max_bytes: usize,
        /// Size of the last attempt.
        size: usize,
        /// Quality of the last attempt.
        quality: u8,
    },
}

/// Turns a frame into a JPEG file. Alpha is ignored: premultiplied colors are
/// encoded as they are, which is what the Skia encoder does.
pub trait JpegEncoder {
    /// Encodes the whole frame.
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError>;
}
