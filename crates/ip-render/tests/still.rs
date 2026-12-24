//! A profile drawn once into a PNG file, with everything it shows already loaded.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use common::context;
use image_common::{BLACK, BLUE, GREEN, RED, Web, solid, web_image};
use ip_eval::Locale;
use ip_model::{DisplayItem, GaugeImage, GaugeItem, Profile, SensorType};
use ip_render::{Decorations, Pixels, RenderError, Renderer};
use ip_sensors::Snapshot;

use std::sync::Arc;

use crate::chart_common::{number, snapshot};

fn profile() -> Profile {
    Profile {
        width: 100,
        height: 40,
        background_color: "#FF000000".to_owned(),
        ..Profile::default()
    }
}

/// An SVG is measured and then drawn: one round more than a raster picture.
fn green_svg() -> Vec<u8> {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><!--{}-->\
         <rect width=\"10\" height=\"10\" fill=\"#00ff00\"/></svg>",
        " ".repeat(512),
    )
    .into_bytes()
}

fn save(items: &[DisplayItem], snapshot: &Snapshot, name: &str) -> (PathBuf, usize) {
    let web = Arc::new(Web::default());
    web.serve("http://test/red", solid(RED));
    web.serve("http://test/blue", solid(BLUE));
    web.serve("http://test/green", solid(GREEN));
    web.serve("http://test/svg", green_svg());
    let mut renderer = Renderer::new();
    renderer.set_svg_reader(image_common::svg_reader());
    renderer.set_network(web);
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let locale = Locale::INVARIANT;
    let frame_context = context(snapshot, &locale);
    let failures = renderer
        .save_png(
            &profile(),
            items,
            &frame_context,
            &Decorations::default(),
            &path,
            Duration::from_secs(20),
        )
        .unwrap();
    (path, failures.len())
}

fn pixel(path: &PathBuf, x: usize, y: usize) -> [u8; 4] {
    let pixels = Pixels::from_png(&fs::read(path).unwrap()).unwrap();
    assert_eq!((pixels.width(), pixels.height()), (100, 40));
    let at = (y * 100 + x) * 4;
    pixels.data()[at..at + 4].try_into().unwrap()
}

#[test]
fn the_file_holds_the_pictures_that_had_to_be_downloaded() {
    let items = [DisplayItem::Image(web_image("http://test/red"))];
    let (path, failures) = save(&items, &Snapshot::default(), "still-web.png");
    assert_eq!(failures, 0);
    assert_eq!(pixel(&path, 5, 5), RED);
    assert_eq!(pixel(&path, 50, 30), BLACK);
}

/// The image of the value of a gauge is asked for only once the needle is there, after
/// the first frame.
#[test]
fn a_gauge_shows_the_image_of_its_value_at_once() {
    let image = |url| GaugeImage::Image(web_image(url));
    let mut gauge = GaugeItem {
        images: vec![
            image("http://test/red"),
            image("http://test/blue"),
            image("http://test/svg"),
        ],
        animation_speed: 1.0,
        ..GaugeItem::default()
    };
    (gauge.base.x, gauge.base.y) = (0, 0);
    gauge.binding.sensor_type = SensorType::Plugin;
    gauge.binding.plugin_sensor_id = "full".to_owned();
    let values = snapshot([("full".to_owned(), number(100.0))]);
    let (path, failures) = save(&[DisplayItem::Gauge(gauge)], &values, "still-gauge.png");
    assert_eq!(failures, 0);
    assert_eq!(pixel(&path, 1, 1), GREEN);
}

#[test]
fn a_file_that_cannot_be_written_is_an_error() {
    let locale = Locale::INVARIANT;
    let readings = Snapshot::default();
    let mut renderer = Renderer::new();
    let saved = renderer.save_png(
        &profile(),
        &[],
        &context(&readings, &locale),
        &Decorations::default(),
        &PathBuf::from("/nonexistent/never/still.png"),
        Duration::ZERO,
    );
    assert!(matches!(saved, Err(RenderError::Save(_))), "{saved:?}");
}
