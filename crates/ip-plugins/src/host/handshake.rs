//! What is collected between `InitializeAsync` and the moment the plugins are known.

use std::collections::BTreeMap;

use crate::{Container, ImageDescriptor, Notification, PluginMetadata};

type Containers = BTreeMap<String, Vec<Container>>;

#[derive(Default)]
pub(super) struct Handshake {
    answer: Option<Vec<PluginMetadata>>,
    loaded: Option<(Vec<PluginMetadata>, Containers)>,
    /// Images that moved before the list of plugins arrived: the original drops these and
    /// keeps the name of a memory already closed (`PluginHostConnection.cs:437`).
    resizes: Vec<(String, ImageDescriptor)>,
}

impl Handshake {
    /// Keeps what belongs to the handshake and gives back any other notification.
    pub(super) fn take(&mut self, notification: Notification) -> Option<Notification> {
        match notification {
            Notification::PluginsLoaded {
                plugins,
                containers,
            } => self.loaded = Some((plugins, containers)),
            Notification::ImageResize { plugin_id, image } => {
                self.resizes.push((plugin_id, image));
            }
            other => return Some(other),
        }
        None
    }

    /// The answer to `InitializeAsync`.
    pub(super) fn answered(&mut self, plugins: Vec<PluginMetadata>) {
        self.answer = Some(plugins);
    }

    pub(super) fn is_complete(&self) -> bool {
        self.answer.is_some() && self.loaded.is_some()
    }

    /// The plugins and their containers; without the notification, those of the answer and
    /// no containers, as the original. `None` when the answer never came.
    pub(super) fn finish(self) -> Option<(Vec<PluginMetadata>, Containers)> {
        let answer = self.answer?;
        let (mut plugins, containers) = self.loaded.unwrap_or((answer, Containers::new()));
        for (plugin_id, image) in &self.resizes {
            apply_resize(&mut plugins, plugin_id, image);
        }
        Some((plugins, containers))
    }
}

/// Moves one image to its new memory. The notification carries the id in place of the name,
/// which is kept.
pub(super) fn apply_resize(plugins: &mut [PluginMetadata], plugin_id: &str, to: &ImageDescriptor) {
    let images = plugins
        .iter_mut()
        .filter(|plugin| plugin.id == plugin_id)
        .flat_map(|plugin| &mut plugin.image_descriptors);
    for image in images.filter(|image| image.id == to.id) {
        let name = std::mem::take(&mut image.name);
        *image = to.clone();
        image.name = name;
    }
}
