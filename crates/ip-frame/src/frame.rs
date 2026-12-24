//! The frame itself.

use std::sync::atomic::{AtomicU64, Ordering};

use crate::{AlphaType, FrameError, PixelFormat};

/// No panel comes close; it keeps a bad size from exhausting the memory.
const MAX_BYTES: usize = 256 * 1024 * 1024;

static NEXT_VERSION: AtomicU64 = AtomicU64::new(1);

fn next_version() -> u64 {
    NEXT_VERSION.fetch_add(1, Ordering::Relaxed)
}

/// A picture with rows stored top down and without padding.
#[derive(Debug, Clone)]
pub struct Frame {
    width: u32,
    height: u32,
    format: PixelFormat,
    alpha: AlphaType,
    data: Vec<u8>,
    version: u64,
}

/// Buffer length for a size, or why the size is not acceptable.
fn buffer_length(width: u32, height: u32, format: PixelFormat) -> Result<usize, FrameError> {
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(format.bytes_per_pixel()))
        .filter(|&length| length > 0 && length <= MAX_BYTES)
        .ok_or(FrameError::Dimensions { width, height })?;
    if format == PixelFormat::Uyvy && !width.is_multiple_of(2) {
        return Err(FrameError::OddWidth(width));
    }
    Ok(length)
}

impl Frame {
    /// Wraps a buffer of exactly `width * height` pixels.
    pub fn new(
        width: u32,
        height: u32,
        format: PixelFormat,
        alpha: AlphaType,
        data: Vec<u8>,
    ) -> Result<Self, FrameError> {
        let expected = buffer_length(width, height, format)?;
        if data.len() != expected {
            let actual = data.len();
            return Err(FrameError::BufferLength { expected, actual });
        }
        let version = next_version();
        Ok(Self {
            width,
            height,
            format,
            alpha,
            data,
            version,
        })
    }

    /// An opaque black frame.
    pub fn black(width: u32, height: u32, format: PixelFormat) -> Result<Self, FrameError> {
        let length = buffer_length(width, height, format)?;
        let data = match format {
            PixelFormat::Rgba8888 | PixelFormat::Bgra8888 => [0, 0, 0, 255].repeat(length / 4),
            PixelFormat::Uyvy => [0x80, 0x10].repeat(length / 2),
            _ => vec![0; length],
        };
        Self::new(width, height, format, AlphaType::Opaque, data)
    }

    /// An opaque frame computed from another one, so its size is already valid.
    pub(crate) fn derived(width: u32, height: u32, format: PixelFormat, data: Vec<u8>) -> Self {
        let (alpha, version) = (AlphaType::Opaque, next_version());
        Self {
            width,
            height,
            format,
            alpha,
            data,
            version,
        }
    }

    pub(crate) fn with_alpha(mut self, alpha: AlphaType) -> Self {
        self.alpha = alpha;
        self
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Refuses a frame that is not exactly the given size. The renderer fits the
    /// picture to the panel; a driver sends it as it is or not at all.
    pub fn require_size(&self, width: u32, height: u32) -> Result<(), FrameError> {
        let (expected, actual) = ((width, height), (self.width, self.height));
        if expected != actual {
            return Err(FrameError::Size { expected, actual });
        }
        Ok(())
    }

    /// Declared pixel format.
    pub fn format(&self) -> PixelFormat {
        self.format
    }

    /// Declared alpha type.
    pub fn alpha(&self) -> AlphaType {
        self.alpha
    }

    /// Bytes of one row.
    pub fn stride(&self) -> usize {
        self.width as usize * self.format.bytes_per_pixel()
    }

    /// The pixels.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The pixels, for writing; the frame gets a new version.
    pub fn data_mut(&mut self) -> &mut [u8] {
        self.version = next_version();
        &mut self.data
    }

    /// The buffer, without the frame around it.
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }

    /// Number that differs between frames whose pixels may differ. A clone keeps
    /// it, so a driver can remember it to tell whether it has already sent this.
    pub fn version(&self) -> u64 {
        self.version
    }
}
