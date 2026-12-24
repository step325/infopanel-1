//! The pictures the plugins draw, as the renderer asks for them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use ip_plugins::{ImageError, PluginImages, RgbaImage};
use ip_render::{PluginFrame, PluginImageSource};

/// The reader of one drawing thread.
pub(crate) struct Pictures {
    images: Arc<PluginImages>,
    /// The last frame of each image: a copy that fails leaves it as it was.
    kept: RefCell<HashMap<(String, String), RgbaImage>>,
}

impl Pictures {
    pub(crate) fn new(images: Arc<PluginImages>) -> Self {
        Self {
            images,
            kept: RefCell::default(),
        }
    }
}

impl PluginImageSource for Pictures {
    fn frame(&self, plugin: &str, image: &str, pixels: &mut Vec<u8>) -> PluginFrame {
        let mut kept = self.kept.borrow_mut();
        let key = (plugin.to_owned(), image.to_owned());
        let frame = kept.entry(key.clone()).or_default();
        let read = self.images.read(plugin, image, frame);
        if matches!(read, Err(ImageError::NoSuchImage)) {
            kept.remove(&key);
            return PluginFrame::Unknown;
        }
        if frame.pixels.is_empty() {
            let declared = self.images.declared(plugin, image);
            let (width, height) = declared.unwrap_or_default();
            return PluginFrame::Nothing { width, height };
        }
        pixels.clear();
        pixels.extend_from_slice(&frame.pixels);
        PluginFrame::Picture {
            width: frame.width,
            height: frame.height,
        }
    }
}
