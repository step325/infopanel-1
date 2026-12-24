//! The images a plugin draws: they do not travel on the pipe but live in a named shared
//! memory with a 16 byte header (active buffer, width, height, reserved) and two buffers
//! of premultiplied RGBA pixels (`PluginImageWriter.cs:11-16`).
//!
//! [`ImageReader`] reads one memory, [`PluginImages`] keeps those of all the hosts. The
//! memory is opened through [`ImageOpener`], on Windows the `windows` module.

mod error;
mod reader;
mod set;
#[cfg(windows)]
#[allow(unsafe_code)]
pub mod windows;

use std::io;
use std::sync::Arc;

pub use error::ImageError;
pub use reader::ImageReader;
pub use set::{ImageFailure, PluginImages};

/// A raw picture: 8 bit RGBA with premultiplied alpha, rows without padding.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RgbaImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height * 4` bytes, row by row from the top.
    pub pixels: Vec<u8>,
}

/// A shared memory as its reader sees it, while another process writes it.
pub trait ImageMemory: Send + Sync {
    /// Bytes that can be read.
    fn size(&self) -> usize;

    /// The first four bytes, the active buffer: read in one go, and before anything the
    /// caller reads next (acquire).
    fn active_index(&self) -> u32;

    /// Copies `into.len()` bytes from `offset`; `false`, copying nothing, past the end.
    fn read(&self, offset: usize, into: &mut [u8]) -> bool;
}

/// Opens shared memories by name, read only and never creating one.
pub trait ImageOpener: Send + Sync {
    /// The first `size` bytes of the memory `name`.
    fn open(&self, name: &str, size: usize) -> io::Result<Arc<dyn ImageMemory>>;
}

/// The plugin id and image id of the value of an image entry,
/// `plugin-image://{pluginId}/{imageId}` (`Cache.cs:78-91`); `None` for any other text.
pub fn plugin_image_uri(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix("plugin-image://")?.split_once('/')
}
