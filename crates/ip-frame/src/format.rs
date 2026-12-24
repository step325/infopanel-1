//! Pixel formats and alpha types.

/// Byte layout of one frame, in memory order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// Red, green, blue, alpha.
    Rgba8888,
    /// Blue, green, red, alpha.
    Bgra8888,
    /// Red, green, blue.
    Rgb888,
    /// Blue, green, red.
    Bgr888,
    /// 5-6-5 bits, low byte first.
    Rgb565Le,
    /// 5-6-5 bits, high byte first.
    Rgb565Be,
    /// 4:2:2 as `U Y0 V Y1` for each pair of pixels.
    Uyvy,
}

/// How the color channels relate to the alpha channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaType {
    /// Alpha is meaningless or absent.
    Opaque,
    /// Color channels are already multiplied by alpha.
    Premultiplied,
}

impl PixelFormat {
    /// Bytes taken by one pixel (on average for UYVY).
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgba8888 | Self::Bgra8888 => 4,
            Self::Rgb888 | Self::Bgr888 => 3,
            Self::Rgb565Le | Self::Rgb565Be | Self::Uyvy => 2,
        }
    }

    /// Positions of red and blue for the formats with one byte per channel.
    pub(crate) const fn red_and_blue(self) -> Option<(usize, usize)> {
        match self {
            Self::Rgba8888 | Self::Rgb888 => Some((0, 2)),
            Self::Bgra8888 | Self::Bgr888 => Some((2, 0)),
            Self::Rgb565Le | Self::Rgb565Be | Self::Uyvy => None,
        }
    }
}
