//! The CPU surface the drawing thread owns.

use ip_frame::{AlphaType as FrameAlpha, Frame, PixelFormat};
use skia_safe::{AlphaType, Canvas, ColorType, Image, ImageInfo, surfaces};

use crate::RenderError;

/// The pixels of the frames: premultiplied BGRA, as the C# bitmaps on Windows.
pub(crate) fn info(width: i32, height: i32) -> ImageInfo {
    ImageInfo::new(
        (width, height),
        ColorType::BGRA8888,
        AlphaType::Premul,
        None,
    )
}

/// A raster surface of one size.
pub(crate) struct Surface {
    surface: skia_safe::Surface,
    size: (i32, i32),
}

impl Surface {
    pub(crate) fn new(width: i32, height: i32) -> Result<Self, RenderError> {
        let error = RenderError::Surface { width, height };
        // No panel comes close, and Skia must not be asked for gigabytes.
        let pixels = i64::from(width) * i64::from(height);
        if width <= 0 || height <= 0 || pixels > 64 * 1024 * 1024 {
            return Err(error);
        }
        let surface = surfaces::raster(&info(width, height), None, None).ok_or(error)?;
        Ok(Self {
            surface,
            size: (width, height),
        })
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        self.size
    }

    pub(crate) fn canvas(&mut self) -> &Canvas {
        self.surface.canvas()
    }

    /// What is drawn, as a picture to copy elsewhere.
    pub(crate) fn image(&mut self) -> Image {
        self.surface.image_snapshot()
    }

    /// A copy of the pixels, which is all that leaves the drawing thread.
    pub(crate) fn frame(&mut self) -> Result<Frame, RenderError> {
        let (width, height) = self.size;
        let row = width as usize * 4;
        let mut data = vec![0; row * height as usize];
        let read = self
            .surface
            .read_pixels(&info(width, height), &mut data, row, (0, 0));
        if !read {
            return Err(RenderError::Surface { width, height });
        }
        let (format, alpha) = (PixelFormat::Bgra8888, FrameAlpha::Premultiplied);
        Ok(Frame::new(
            width as u32,
            height as u32,
            format,
            alpha,
            data,
        )?)
    }
}
