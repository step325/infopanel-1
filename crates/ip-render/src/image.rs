//! Images, animations, SVG, gauges and plugin images (`LockedImage.cs`, `Cache.cs` and
//! the image and gauge branches of `PanelDraw`).
//!
//! The pictures are cached by path or address, loaded on threads of their own and drawn
//! by the thread that owns the renderer. Time is that of [`crate::ChartClock::now`].
//!
//! Nothing here reads or draws an SVG: the `infopanel-svg` helper does all of that work
//! in a process with a limit on memory and on time, and gives back pixels, which are a
//! picture like any other. An SVG built to stall or to end whoever draws it costs its
//! own picture only.
//!
//! An SVG is first only measured, then drawn at the sizes its elements show it at; what
//! fails at one size leaves on screen what there is.
//!
//! What the program itself guards: which files and addresses are opened (below), that
//! only regular files are read, how large they are, how many are read at once, how many
//! bytes of downloaded SVG files wait for the helper (`loader/room.rs`) and how many
//! bytes of SVG files and drawings are held (`store/budget.rs`).
//!
//! Unlike the original, which opens whatever path an element names, a relative one has to
//! be a plain file name of the assets, an element of the web or of a stream goes to the
//! network only, and a path to another computer or to a device is never opened. Profiles are passed between people: `..` would reach any file of the
//! user, and opening `\\server\share` logs in there by itself, handing over the
//! credentials of the user.

mod animation;
mod asset;
mod draw;
mod drawn_video;
mod element;
mod found;
mod gauge;
#[cfg(test)]
#[path = "../tests/image_common/helper_path.rs"]
mod helper_path;
mod kept;
mod loader;
mod placeholder;
mod plugin;
mod settings;
mod source;
mod store;
mod vector;
mod video;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use ip_eval::GaugeState;
use ip_model::ItemId;

pub(crate) use source::Origin;
pub(crate) use store::Wanted;

pub use kept::AskedPictures;
pub use source::{Network, PluginFrame, PluginImageSource, USER_AGENT};
pub use store::ImageLoadError;

/// What a renderer keeps about images between frames.
#[derive(Default)]
pub(crate) struct ImageState {
    pub(crate) store: store::ImageStore,
    pub(crate) videos: video::Videos,
    assets: Option<PathBuf>,
    plugins: Option<Box<dyn PluginImageSource>>,
    /// Where the needle of each gauge is. An item costs a few bytes, and an item keeps
    /// its place however long it is not drawn, as in the C#.
    pub(crate) gauges: HashMap<ItemId, GaugeState>,
    /// Buffer of the plugin images.
    pixels: Vec<u8>,
}

impl ImageState {
    /// Takes what has arrived since the last frame.
    pub(crate) fn receive(&mut self, now: Duration) {
        self.store.receive(now);
        self.videos.receive();
    }

    /// Drops what has not been asked for, pictures and videos.
    pub(crate) fn sweep(&mut self, now: Duration) {
        self.store.sweep(now);
        self.videos.sweep(now);
    }

    /// The folder of the assets of a profile.
    pub(crate) fn folder(&self, profile: &str) -> Option<PathBuf> {
        Some(self.assets.as_ref()?.join(profile))
    }
}
