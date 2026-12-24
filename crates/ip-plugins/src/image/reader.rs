//! Copying the active buffer of one image (`ProxyPluginImage.cs:67-82`), checked.

use std::mem;
use std::sync::Arc;
use std::sync::atomic::{Ordering, fence};

use super::{ImageError, ImageMemory, ImageOpener, RgbaImage};
use crate::ImageDescriptor;

const HEADER: usize = 16;
/// Largest width or height accepted.
const MAX_SIDE: u32 = 16_384;
/// Largest frame accepted, in bytes.
const MAX_FRAME: u64 = 256 * 1024 * 1024;
/// Copies tried before giving up on a frame.
const ATTEMPTS: u32 = 3;

/// The sizes of an image, from its descriptor alone (`PluginImageWriter.cs:174-177`).
struct Layout {
    width: u32,
    height: u32,
    frame: usize,
}

impl Layout {
    fn of(image: &ImageDescriptor) -> Result<Self, ImageError> {
        Self::checked(image).ok_or(ImageError::Descriptor {
            width: image.width,
            height: image.height,
            buffer_size: image.buffer_size,
        })
    }

    fn checked(image: &ImageDescriptor) -> Option<Self> {
        let side = |value: i32| {
            let value = u32::try_from(value).ok()?;
            (1..=MAX_SIDE).contains(&value).then_some(value)
        };
        let (width, height) = (side(image.width)?, side(image.height)?);
        let frame = u64::from(width) * u64::from(height) * 4;
        let declared = u64::try_from(image.buffer_size).ok()?;
        let fits = frame <= MAX_FRAME && HEADER as u64 + 2 * frame <= declared;
        Some(Self {
            width,
            height,
            frame: usize::try_from(frame).ok().filter(|_| fits)?,
        })
    }

    /// Bytes of the whole memory.
    fn size(&self) -> usize {
        HEADER + 2 * self.frame
    }
}

/// One open image.
pub struct ImageReader {
    /// Kept mapped for as long as the reader lives, whatever the host does.
    memory: Arc<dyn ImageMemory>,
    layout: Layout,
    /// Where a frame is copied before it is known to be whole.
    scratch: Vec<u8>,
}

impl ImageReader {
    /// Opens the memory of `image`, once its declared sizes make sense.
    pub fn open(opener: &dyn ImageOpener, image: &ImageDescriptor) -> Result<Self, ImageError> {
        let layout = Layout::of(image)?;
        let memory = opener.open(&image.mmf_name, layout.size())?;
        if memory.size() < layout.size() {
            return Err(ImageError::ShortMemory);
        }
        Ok(Self {
            memory,
            layout,
            scratch: Vec::new(),
        })
    }

    /// Puts the latest frame in `frame`, whose buffer is reused; on an error `frame` is
    /// left as it was. Before the plugin draws, the frame is all transparent.
    ///
    /// The index is read again after the copy, and the copy repeated if a frame was
    /// published meanwhile. Two published during one copy leave the same index and are not
    /// seen: the memory has no frame counter.
    pub fn read_into(&mut self, frame: &mut RgbaImage) -> Result<(), ImageError> {
        self.scratch.resize(self.layout.frame, 0);
        for _ in 0..ATTEMPTS {
            let active = self.memory.active_index();
            if active > 1 {
                return Err(ImageError::BadIndex(active));
            }
            self.check_header()?;
            let offset = HEADER + active as usize * self.layout.frame;
            if !self.memory.read(offset, &mut self.scratch) {
                return Err(ImageError::ShortMemory);
            }
            // The copy must not be moved past the second look at the index.
            fence(Ordering::Acquire);
            if self.memory.active_index() == active {
                mem::swap(&mut frame.pixels, &mut self.scratch);
                frame.width = self.layout.width;
                frame.height = self.layout.height;
                return Ok(());
            }
        }
        Err(ImageError::Torn)
    }

    fn check_header(&self) -> Result<(), ImageError> {
        let word = |offset| {
            let mut bytes = [0; 4];
            let read = self.memory.read(offset, &mut bytes);
            // The host is on this PC: the byte order is that of the machine.
            read.then(|| u32::from_ne_bytes(bytes))
                .ok_or(ImageError::ShortMemory)
        };
        let (width, height) = (word(4)?, word(8)?);
        if width == 0 || height == 0 {
            return Err(ImageError::Empty);
        }
        if (width, height) != (self.layout.width, self.layout.height) {
            return Err(ImageError::HeaderMismatch { width, height });
        }
        Ok(())
    }
}
