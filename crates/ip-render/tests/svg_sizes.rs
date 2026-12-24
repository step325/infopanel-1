//! An SVG is drawn by the helper at the size each element shows it at. Until that arrives
//! the frame shows the picture it has, stretched, and never waits.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use chart_common::{number, snapshot};
use image_common::{BLUE, Studio, file_image, pixel, svg_reader, web_image};
use ip_model::{DisplayItem, GaugeImage, GaugeItem, SensorType};
use ip_render::Rendered;
use ip_svg::{Reader, Request};

/// Writes a file long enough to be taken for an SVG.
fn svg(name: &str, root: &str, body: &str) -> PathBuf {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" {root}><!--{}-->{body}</svg>",
        " ".repeat(512),
    );
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&file, svg).unwrap();
    file
}

fn shown_at(file: &Path, x: i32, size: (i32, i32)) -> DisplayItem {
    let mut item = file_image(&file.to_string_lossy());
    item.image.relative_path = false;
    item.base.x = x;
    (item.image.width, item.image.height) = size;
    DisplayItem::Image(item)
}

/// Each size is what a drawing at that size is, not an enlargement: more sizes than
/// drawings on their way at once, all of them on screen together.
#[test]
fn a_picture_shown_at_seven_sizes_is_sharp_at_each() {
    let circle = "<circle cx=\"5\" cy=\"5\" r=\"4.5\" fill=\"#0000ff\"/>";
    let file = svg("circle.svg", "width=\"10\" height=\"10\"", circle);
    let places = [
        ((0, 0), (10, 10)),
        ((12, 0), (38, 38)),
        ((52, 0), (44, 22)),
        ((0, 12), (8, 8)),
        ((0, 22), (6, 6)),
        ((52, 24), (14, 14)),
        ((68, 24), (12, 12)),
    ];
    let items = places.map(|((x, y), size)| {
        let mut item = shown_at(&file, x, size);
        if let DisplayItem::Image(image) = &mut item {
            image.base.y = y;
        }
        item
    });
    let mut studio = Studio::new();
    studio.loaded(&items);
    studio.settle();
    let drawn = studio.draw(&items);
    let bytes = std::fs::read(&file).unwrap();
    for ((x, y), (width, height)) in places {
        let asked = Request::Size(width as u32, height as u32);
        let direct = Reader::new(svg_reader()).draw(&bytes, asked).unwrap();
        let mut apart = 0;
        for row in 0..height as usize {
            for column in 0..width as usize {
                let at = (row * width as usize + column) * 4;
                let found = pixel(&drawn, x as usize + column, y as usize + row);
                // Over black, a premultiplied color is the color seen.
                let far = (0..3).any(|c| found[c].abs_diff(direct.pixels[at + c]) > 2);
                apart += usize::from(far);
            }
        }
        assert_eq!(apart, 0, "{width}x{height}");
    }
}

/// An icon of a large view box with a common glow takes more memory at that size than
/// the helper has: only the size of the element is drawn.
#[test]
fn a_picture_too_heavy_at_its_natural_size_is_shown_at_that_of_its_element() {
    let glow = common::data_in("images", "glow.svg");
    let mut studio = Studio::new();
    let drawn = studio.loaded(&[shown_at(&glow, 0, (40, 40))]);
    assert_eq!(pixel(&drawn, 20, 20), BLUE);
    assert_eq!(studio.renderer.take_image_errors(), []);
}

/// The needle of a gauge that comes back to an image after a long time finds it as sharp
/// as it left it, in the frame it comes back.
#[test]
fn a_gauge_back_on_an_image_shows_it_sharp_at_once() {
    let halves = "<rect width=\"1\" height=\"2\" fill=\"#ff0000\"/>\
                  <rect x=\"1\" width=\"1\" height=\"2\" fill=\"#0000ff\"/>";
    let size = "width=\"2\" height=\"2\"";
    let image = |name| {
        let file = svg(name, size, halves);
        let mut item = file_image(&file.to_string_lossy());
        item.image.relative_path = false;
        GaugeImage::Image(item)
    };
    let mut gauge = GaugeItem {
        images: vec![image("needle-low.svg"), image("needle-high.svg")],
        animation_speed: 0.0,
        ..GaugeItem::default()
    };
    (gauge.base.x, gauge.base.y) = (0, 0);
    (gauge.width, gauge.height) = (40, 40);
    gauge.binding.sensor_type = SensorType::Plugin;
    gauge.binding.plugin_sensor_id = "load".to_owned();
    let items = [DisplayItem::Gauge(gauge)];
    let value = |load| snapshot([("load".to_owned(), number(load))]);
    let row = |drawn: &Rendered| (12..28).map(|x| pixel(drawn, x, 20)[2]).collect::<Vec<_>>();
    let sharp = [[255; 8], [0; 8]].concat();
    let mut studio = Studio::new();
    studio.snapshot = value(0.0);
    assert_eq!(row(&studio.loaded(&items)), sharp);
    studio.snapshot = value(100.0);
    studio.now = Duration::from_secs(1);
    studio.loaded(&items);
    for second in [8, 14] {
        studio.at(second, &items);
    }
    studio.snapshot = value(0.0);
    assert_eq!(row(&studio.at(15, &items)), sharp);
}

/// A box beyond the largest surface is drawn at the largest, and stretched.
#[test]
fn a_picture_shown_far_larger_than_the_limits_is_still_drawn() {
    let square = "<rect width=\"10\" height=\"10\" fill=\"#0000ff\"/>";
    let file = svg("huge.svg", "width=\"10\" height=\"10\"", square);
    let mut studio = Studio::new();
    let drawn = studio.loaded(&[shown_at(&file, 0, (100_000, 50_000))]);
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    assert_eq!(pixel(&drawn, 50, 20), BLUE);
    assert!(studio.renderer.take_image_errors().is_empty());
}

/// Refused as it comes: it takes no place in the line for the helper.
#[test]
fn a_downloaded_svg_too_large_for_the_helper_does_not_wait_for_it() {
    let url = "http://example.test/huge.svg";
    let mut svg = b"<svg>".to_vec();
    svg.resize(ip_svg::LARGEST + 1, b' ');
    let mut studio = Studio::without_svg_reader();
    studio.web.serve(url, svg);
    studio.loaded(&[DisplayItem::Image(web_image(url))]);
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors[0].reason, "the SVG is too large", "{errors:?}");
}
