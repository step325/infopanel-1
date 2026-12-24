//! Images, animations, SVG, gauges and plugin images (`LockedImage.cs`, `Cache.cs` and
//! the image and gauge branches of `PanelDraw`).
//!
//! The pictures are cached by path or address, loaded on threads of their own and drawn
//! by the thread that owns the renderer. Time is that of [`crate::ChartClock::now`].
//!
//! Unlike the original, which opens whatever path an element names, a relative one has to
//! be a plain file name of the assets, and a path to another computer or to a device is
//! never opened. Profiles are passed between people: `..` would reach any file of the
//! user, and opening `\\server\share` logs in there by itself, handing over the
//! credentials of the user.

mod animation;
mod asset;
mod draw;
mod element;
mod found;
mod gauge;
#[cfg(test)]
#[path = "../tests/image_common/helper_path.rs"]
mod helper_path;
mod loader;
mod placeholder;
mod plugin;
mod settings;
mod source;
mod store;
mod svg;

use std::collections::HashMap;
use std::path::PathBuf;

use ip_eval::GaugeState;
use ip_model::ItemId;

pub(crate) use source::Origin;
pub(crate) use store::Wanted;

pub use source::{Network, PluginFrame, PluginImageSource, USER_AGENT};
pub use store::ImageLoadError;

/// What a renderer keeps about images between frames.
#[derive(Default)]
pub(crate) struct ImageState {
    pub(crate) store: store::ImageStore,
    assets: Option<PathBuf>,
    plugins: Option<Box<dyn PluginImageSource>>,
    /// Where the needle of each gauge is. An item costs a few bytes, and an item keeps
    /// its place however long it is not drawn, as in the C#.
    pub(crate) gauges: HashMap<ItemId, GaugeState>,
    /// Buffer of the plugin images.
    pixels: Vec<u8>,
}

impl ImageState {
    /// The folder of the assets of a profile.
    pub(crate) fn folder(&self, profile: &str) -> Option<PathBuf> {
        Some(self.assets.as_ref()?.join(profile))
    }
}
