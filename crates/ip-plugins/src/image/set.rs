//! The images of all the loaded plugins, followed through the events of the manager.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{ImageError, ImageOpener, ImageReader, RgbaImage};
use crate::{HostEvent, ImageDescriptor, Notification, PluginMetadata};

/// An image that could not be opened, to be logged.
#[derive(Debug)]
pub struct ImageFailure {
    /// Its plugin.
    pub plugin_id: String,
    /// The image.
    pub image_id: String,
    /// Why.
    pub error: ImageError,
}

/// `None` while the memory could not be opened.
type Shared = Option<Arc<Mutex<ImageReader>>>;

/// An image with the width and height its plugin declares.
struct Held {
    reader: Shared,
    declared: (u32, u32),
}

struct Plugin {
    /// The plugin folder whose host has it.
    key: String,
    images: BTreeMap<String, Held>,
}

/// The open images, by plugin id and image id.
pub struct PluginImages {
    opener: Box<dyn ImageOpener>,
    plugins: Mutex<BTreeMap<String, Plugin>>,
}

impl PluginImages {
    /// No images yet.
    pub fn new(opener: Box<dyn ImageOpener>) -> Self {
        Self {
            opener,
            plugins: Mutex::default(),
        }
    }

    fn plugins(&self) -> MutexGuard<'_, BTreeMap<String, Plugin>> {
        self.plugins.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens, moves and forgets images as `event` says.
    ///
    /// The manager holds back a resize that precedes the list of plugins and puts it in
    /// the list, so `Loaded` already names the latest memories.
    pub fn apply(&self, event: &HostEvent) -> Vec<ImageFailure> {
        let mut failures = Vec::new();
        match event {
            HostEvent::Loaded { key, plugins, .. } => self.load(key, plugins, &mut failures),
            HostEvent::Unloaded { key, plugin_ids } => {
                self.plugins()
                    .retain(|id, plugin| plugin.key != *key || !plugin_ids.contains(id));
            }
            HostEvent::Notification {
                key,
                notification: Notification::ImageResize { plugin_id, image },
            } => self.resize(key, plugin_id, image, &mut failures),
            _ => {}
        }
        failures
    }

    fn load(&self, key: &str, loaded: &[PluginMetadata], failures: &mut Vec<ImageFailure>) {
        self.plugins().retain(|_, plugin| plugin.key != key);
        for metadata in loaded {
            let images = metadata.image_descriptors.iter().map(|image| {
                let held = self.open(&metadata.id, image, failures);
                (image.id.clone(), held)
            });
            let plugin = Plugin {
                key: key.to_owned(),
                images: images.collect(),
            };
            self.plugins().insert(metadata.id.clone(), plugin);
        }
    }

    /// Only an image already known moves, as in the original
    /// (`PluginHostConnection.cs:437-441`).
    fn resize(
        &self,
        key: &str,
        plugin_id: &str,
        image: &ImageDescriptor,
        failures: &mut Vec<ImageFailure>,
    ) {
        let known = self
            .plugins()
            .get(plugin_id)
            .is_some_and(|plugin| plugin.key == key && plugin.images.contains_key(&image.id));
        if !known {
            return;
        }
        let held = self.open(plugin_id, image, failures);
        if let Some(plugin) = self.plugins().get_mut(plugin_id) {
            plugin.images.insert(image.id.clone(), held);
        }
    }

    fn open(
        &self,
        plugin_id: &str,
        image: &ImageDescriptor,
        failures: &mut Vec<ImageFailure>,
    ) -> Held {
        let side = |value: i32| u32::try_from(value).unwrap_or(0);
        let declared = (side(image.width), side(image.height));
        let reader = match ImageReader::open(self.opener.as_ref(), image) {
            Ok(reader) => Some(Arc::new(Mutex::new(reader))),
            Err(error) => {
                failures.push(ImageFailure {
                    plugin_id: plugin_id.to_owned(),
                    image_id: image.id.clone(),
                    error,
                });
                None
            }
        };
        Held { reader, declared }
    }

    /// The width and height a loaded image declares; `None` for one no plugin has.
    pub fn declared(&self, plugin_id: &str, image_id: &str) -> Option<(u32, u32)> {
        let plugins = self.plugins();
        let held = plugins.get(plugin_id)?.images.get(image_id)?;
        Some(held.declared)
    }

    /// The latest frame of an image, as [`ImageReader::read_into`]. A resize meanwhile
    /// does not unmap the memory being copied.
    pub fn read(
        &self,
        plugin_id: &str,
        image_id: &str,
        frame: &mut RgbaImage,
    ) -> Result<(), ImageError> {
        let shared = self
            .plugins()
            .get(plugin_id)
            .and_then(|plugin| plugin.images.get(image_id))
            .map(|held| held.reader.clone())
            .ok_or(ImageError::NoSuchImage)?
            .ok_or(ImageError::NotOpen)?;
        // The list is free again: only readers of this image wait for the copy.
        let mut reader = shared.lock().unwrap_or_else(PoisonError::into_inner);
        reader.read_into(frame)
    }
}
