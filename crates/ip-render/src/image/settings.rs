//! What the program gives the renderer about images, and what it asks back.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::{ImageLoadError, Network, PluginImageSource};
use crate::Renderer;

impl Renderer {
    /// The `assets` folder of the data folder, which has one folder per profile.
    pub fn set_assets_folder(&mut self, root: PathBuf) {
        self.images.assets = Some(root);
    }

    /// Where web images are downloaded from; without one they fail.
    pub fn set_network(&mut self, network: Arc<dyn Network>) {
        self.images.store.loader.network = Some(network);
    }

    /// The images of the plugins; without a source their elements show the placeholder.
    pub fn set_plugin_images(&mut self, source: Box<dyn PluginImageSource>) {
        self.images.plugins = Some(source);
    }

    /// Blocks until the images asked for by the frames drawn so far have arrived, for a
    /// still picture: the next frame shows them. `false` when the time runs out.
    pub fn wait_for_images(&mut self, timeout: Duration) -> bool {
        self.images.store.loader.wait(timeout)
    }

    /// Whether the frames drawn so far have asked for something not shown yet.
    pub(crate) fn images_pending(&self) -> bool {
        self.images.store.loader.pending()
    }

    /// Forgets a file or address that has changed, so that it is loaded again. `source`
    /// is the full path or the address.
    pub fn invalidate_image(&mut self, source: &str) {
        self.images.store.invalidate(source);
    }

    /// The loads that have failed since the last call, for the log.
    pub fn take_image_errors(&mut self) -> Vec<ImageLoadError> {
        self.images.store.take_errors()
    }
}
