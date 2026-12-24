//! What the program gives the renderer about images, and what it asks back.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ip_svg::Reader;
use skia_safe::{FontMgr, FontStyle};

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

    /// Where the `infopanel-svg` helper is, which reads the SVG files; without it they
    /// fail to load.
    pub fn set_svg_reader(&mut self, program: PathBuf) {
        let mut reader = Reader::new(program);
        // A text that names no family takes the one Skia takes, which only this side
        // knows.
        let face = FontMgr::new().legacy_make_typeface(None, FontStyle::normal());
        if let Some(face) = face {
            reader = reader.with_font_family(face.family_name());
        }
        self.images.store.loader.svg = Some(reader);
    }

    /// The images of the plugins; without a source their elements show the placeholder.
    pub fn set_plugin_images(&mut self, source: Box<dyn PluginImageSource>) {
        self.images.plugins = Some(source);
    }

    /// The folders where `ffmpeg` and `ffprobe` are looked for to play videos, in
    /// place of the one of the program and those of `PATH`.
    pub fn set_ffmpeg_folders(&mut self, folders: Vec<PathBuf>) {
        self.images.videos.folders = Some(folders);
    }

    /// Stops the videos and forgets the pictures not asked for during the last 10
    /// seconds, as every frame does: for when no frame is drawn, or a video that nobody
    /// looks at would go on. `now` is the time of [`crate::ChartClock::now`].
    pub fn drop_unused(&mut self, now: Duration) {
        self.images.sweep(now);
    }

    /// Blocks until the images asked for by the frames drawn so far have arrived, and
    /// the videos have their first frame, for a still picture: the next frame shows
    /// them. `false` when the time runs out.
    pub fn wait_for_images(&mut self, timeout: Duration) -> bool {
        let started = Instant::now();
        let loaded = self.images.store.loader.wait(timeout);
        let left = timeout.saturating_sub(started.elapsed());
        self.images.videos.wait(left) && loaded
    }

    /// Whether the frames drawn so far have asked for something not shown yet.
    pub(crate) fn images_pending(&self) -> bool {
        self.images.store.loader.pending() || self.images.videos.pending()
    }

    /// Forgets a file or address that has changed, so that it is loaded again. `source`
    /// is the full path or the address.
    pub fn invalidate_image(&mut self, source: &str) {
        self.images.store.invalidate(source);
        self.images.videos.forget(source);
    }

    /// The loads that have failed since the last call, videos included, for the log.
    pub fn take_image_errors(&mut self) -> Vec<ImageLoadError> {
        let mut errors = self.images.store.take_errors();
        errors.extend(self.images.videos.take_errors());
        errors
    }
}
