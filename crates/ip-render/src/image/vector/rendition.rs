//! The pixels of one drawing, as an image of Skia.

use ip_svg::Picture;
use skia_safe::{AlphaType, ColorType, Data, Image, ImageInfo, images};

/// One drawing.
pub(crate) struct Rendition {
    /// `None` when there is nothing to draw.
    pub(crate) image: Option<Image>,
    /// The box the SVG was stretched into.
    pub(crate) size: (u32, u32),
    /// How far the image goes beyond the box: left, top, right, bottom.
    pub(crate) margins: [u32; 4],
}

/// What the pixels of a box of `size` take.
pub(crate) fn bytes_of(size: (u32, u32)) -> usize {
    size.0 as usize * size.1 as usize * 4
}

/// The pixels of the box of `picture`, without what leaves it.
fn inside(picture: &Picture) -> Vec<u8> {
    let [left, top, ..] = picture.margins.map(|margin| margin as usize);
    let stride = picture.width() as usize * 4;
    let row = picture.size.0 as usize * 4;
    let rows = (0..picture.size.1 as usize).map(|y| (top + y) * stride + left * 4);
    rows.flat_map(|at| &picture.pixels[at..at + row])
        .copied()
        .collect()
}

impl Rendition {
    /// The drawing of `picture`, in `room` bytes if the box fits there: what leaves the
    /// box is given up before the box is.
    pub(crate) fn new(picture: &Picture, room: usize) -> Result<Self, String> {
        let cut = picture.pixels.len() > room && picture.margins != [0; 4];
        let margins = if cut { [0; 4] } else { picture.margins };
        let [left, top, right, bottom] = margins;
        let width = (left + picture.size.0 + right) as i32;
        let height = (top + picture.size.1 + bottom) as i32;
        let image = if width > 0 && height > 0 {
            let color = (ColorType::BGRA8888, AlphaType::Premul);
            let info = ImageInfo::new((width, height), color.0, color.1, None);
            let data = if cut {
                Data::new_copy(&inside(picture))
            } else {
                Data::new_copy(&picture.pixels)
            };
            let image = images::raster_from_data(&info, data, width as usize * 4);
            Some(image.ok_or("cannot make an image of the SVG")?)
        } else {
            None
        };
        Ok(Self {
            image,
            size: picture.size,
            margins,
        })
    }

    /// What its pixels take.
    pub(crate) fn bytes(&self) -> usize {
        let [left, top, right, bottom] = self.margins;
        let size = (left + self.size.0 + right, top + self.size.1 + bottom);
        self.image.as_ref().map_or(0, |_| bytes_of(size))
    }
}
