//! Pictures in memory, to and from PNG.

use ip_frame::{Frame, PixelFormat};
use skia_safe::{Data, EncodedImageFormat, Image, image::CachingHint, images};

use crate::RenderError;
use crate::surface::info;

/// A picture in premultiplied BGRA, rows top down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl Pixels {
    /// Wraps a buffer of exactly `width * height` pixels.
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, RenderError> {
        let expected = u64::from(width) * u64::from(height) * 4;
        let fits = i32::try_from(width).is_ok() && i32::try_from(height).is_ok();
        if !fits || expected == 0 || data.len() as u64 != expected {
            return Err(RenderError::Picture("wrap"));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// The pixels of a BGRA frame.
    pub fn from_frame(frame: &Frame) -> Result<Self, RenderError> {
        if frame.format() != PixelFormat::Bgra8888 {
            return Err(RenderError::Picture("read"));
        }
        Self::new(frame.width(), frame.height(), frame.data().to_vec())
    }

    /// Decodes a PNG.
    pub fn from_png(bytes: &[u8]) -> Result<Self, RenderError> {
        let error = RenderError::Picture("decode");
        let image = Image::from_encoded(Data::new_copy(bytes)).ok_or(error.clone())?;
        let (width, height) = (image.width(), image.height());
        let row = width as usize * 4;
        let mut data = vec![0; row * height as usize];
        let target = info(width, height);
        if !image.read_pixels(&target, &mut data, row, (0, 0), CachingHint::Disallow) {
            return Err(error);
        }
        Self::new(width as u32, height as u32, data)
    }

    /// Encodes as PNG.
    pub fn to_png(&self) -> Result<Vec<u8>, RenderError> {
        let error = RenderError::Picture("encode");
        let info = info(self.width as i32, self.height as i32);
        let data = Data::new_copy(&self.data);
        let image = images::raster_from_data(&info, data, self.width as usize * 4);
        let image = image.ok_or(error.clone())?;
        let encoded = image.encode(None, EncodedImageFormat::PNG, None);
        Ok(encoded.ok_or(error)?.as_bytes().to_vec())
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The bytes, four per pixel.
    pub fn data(&self) -> &[u8] {
        &self.data
    }
}
