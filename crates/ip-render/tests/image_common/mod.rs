//! A frame of 100 by 40 on black with images in it, a network and a plugin that answer
//! as each test says.

#![allow(dead_code, clippy::unwrap_used)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_eval::Locale;
use ip_model::{DisplayItem, ImageItem, ImageType, Profile};
use ip_render::{Network, Pixels, Rendered, Renderer};
use ip_sensors::Snapshot;

use crate::common::{context, data_in};

mod helper_path;
pub use helper_path::svg_reader;
#[cfg(unix)]
pub mod shell;

pub const BLACK: [u8; 4] = [0, 0, 0, 255];
pub const RED: [u8; 4] = [0, 0, 255, 255];
pub const GREEN: [u8; 4] = [0, 255, 0, 255];
pub const BLUE: [u8; 4] = [255, 0, 0, 255];
/// The inside of the placeholder.
pub const PLACEHOLDER: [u8; 4] = [250, 250, 250, 255];

/// The folder that holds the assets of the profiles.
pub fn assets() -> PathBuf {
    data_in("images", "assets")
}

/// A PNG of one color, as blue, green, red, alpha.
pub fn solid(color: [u8; 4]) -> Vec<u8> {
    Pixels::new(4, 4, color.repeat(16))
        .unwrap()
        .to_png()
        .unwrap()
}

/// Answers the pages it was given, and counts the requests.
#[derive(Default)]
pub struct Web {
    pages: Mutex<HashMap<String, Result<Vec<u8>, String>>>,
    calls: AtomicUsize,
}

impl Web {
    pub fn serve(&self, url: &str, body: Vec<u8>) {
        self.pages.lock().unwrap().insert(url.to_owned(), Ok(body));
    }

    pub fn fail(&self, url: &str) {
        let answer = Err("503".to_owned());
        self.pages.lock().unwrap().insert(url.to_owned(), answer);
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Network for Web {
    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let page = self.pages.lock().unwrap().get(url).cloned();
        page.unwrap_or_else(|| Err("404".to_owned()))
    }
}

/// An item for a web image, 20 by 10 in the corner.
pub fn web_image(url: &str) -> ImageItem {
    let mut item = ImageItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.image.image_type = ImageType::Url;
    item.image.http_url = Some(url.to_owned());
    (item.image.width, item.image.height) = (20, 10);
    item
}

/// An item for a file of the profile.
pub fn file_image(name: &str) -> ImageItem {
    let mut item = ImageItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.image.file_path = Some(name.to_owned());
    item.image.relative_path = true;
    item
}

pub struct Studio {
    pub renderer: Renderer,
    pub web: Arc<Web>,
    pub snapshot: Arc<Snapshot>,
    pub now: Duration,
}

impl Studio {
    pub fn new() -> Self {
        let mut studio = Self::without_svg_reader();
        studio.renderer.set_svg_reader(svg_reader());
        studio
    }

    pub fn without_svg_reader() -> Self {
        let web = Arc::new(Web::default());
        let mut renderer = Renderer::new();
        renderer.set_assets_folder(assets());
        renderer.set_network(web.clone());
        Self {
            renderer,
            web,
            snapshot: Arc::new(Snapshot::default()),
            now: Duration::ZERO,
        }
    }

    pub fn draw(&mut self, items: &[DisplayItem]) -> Rendered {
        let profile = Profile {
            width: 100,
            height: 40,
            background_color: "#FF000000".to_owned(),
            ..Profile::default()
        };
        let locale = Locale::INVARIANT;
        let mut frame_context = context(&self.snapshot, &locale);
        frame_context.charts.now = self.now;
        self.renderer
            .render(&profile, items, &frame_context)
            .unwrap()
    }

    /// Moves to a time, in seconds, and draws.
    pub fn at(&mut self, seconds: u64, items: &[DisplayItem]) -> Rendered {
        self.now = Duration::from_secs(seconds);
        self.draw(items)
    }

    /// Waits for what is being loaded.
    pub fn settle(&mut self) {
        assert!(self.renderer.wait_for_images(Duration::from_secs(20)));
    }

    /// Draws, waits for the images and draws again: then once more, for the SVG shown
    /// at another size than its own, which is asked for when first drawn.
    pub fn loaded(&mut self, items: &[DisplayItem]) -> Rendered {
        self.draw(items);
        self.settle();
        self.draw(items);
        self.settle();
        self.draw(items)
    }
}

/// The pixel at a place, as blue, green, red, alpha.
pub fn pixel(rendered: &Rendered, x: usize, y: usize) -> [u8; 4] {
    let data = rendered.frame.data();
    let at = (y * 100 + x) * 4;
    [data[at], data[at + 1], data[at + 2], data[at + 3]]
}
