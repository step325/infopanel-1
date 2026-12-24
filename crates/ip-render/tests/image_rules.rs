//! What an image element does besides its picture: sources, failures and the animation
//! all consumers share.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;

use std::time::Duration;

use chart_common::{number, snapshot};
use image_common::{BLACK, PLACEHOLDER, RED, Studio, file_image, pixel, solid, web_image};
use ip_model::{DisplayItem, HttpImageItem, ImageItem, ImageType, SensorImageItem, SensorType};
use ip_render::{PluginFrame, PluginImageSource, RenderError};
use ip_sensors::Value;

/// The rows of the frame that show the yellow square of `sprite.gif`, by column.
const SQUARE: [usize; 3] = [3, 10, 17];

fn sprite(x: i32, size: (i32, i32)) -> DisplayItem {
    let mut item = file_image("sprite.gif");
    item.base.x = x;
    (item.image.width, item.image.height) = size;
    DisplayItem::Image(item)
}

#[test]
fn every_consumer_sees_the_same_frame_of_an_animation_observed() {
    let mut studio = Studio::new();
    let small = [sprite(0, (0, 0))];
    let both = [sprite(0, (0, 0)), sprite(40, (48, 32))];
    studio.loaded(&small);
    studio.now = Duration::from_millis(101);
    let alone = studio.draw(&small);
    assert_eq!(pixel(&alone, SQUARE[1] + 2, 8), [40, 220, 240, 255]);
    // A second element, another size, later on the same clock: the same frame.
    let together = studio.loaded(&both);
    assert_eq!(pixel(&together, SQUARE[1] + 2, 8), [40, 220, 240, 255]);
    assert_eq!(
        pixel(&together, 40 + 2 * (SQUARE[1] + 2), 16),
        [40, 220, 240, 255]
    );
    assert_eq!(pixel(&together, 40 + 2 * (SQUARE[0] + 2), 16), BLACK);
}

#[test]
fn a_sensor_image_out_of_range_is_neither_drawn_nor_loaded() {
    let mut studio = Studio::new();
    studio.web.serve("http://a/b.png", solid(RED));
    let web = web_image("http://a/b.png");
    let mut item = SensorImageItem {
        base: web.base,
        image: web.image,
        threshold1: 10.0,
        threshold2: 20.0,
        ..SensorImageItem::default()
    };
    item.binding.sensor_type = SensorType::Plugin;
    item.binding.plugin_sensor_id = "load".to_owned();
    let items = [DisplayItem::SensorImage(item)];
    studio.snapshot = snapshot([("load".to_owned(), number(50.0))]);
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), BLACK);
    assert_eq!(studio.web.calls(), 0);
    studio.snapshot = snapshot([("load".to_owned(), number(15.0))]);
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), RED);
}

#[test]
fn an_address_that_is_no_address_leaves_the_placeholder() {
    let mut studio = Studio::new();
    let web = web_image("");
    let mut item = HttpImageItem {
        base: web.base,
        image: web.image,
        ..HttpImageItem::default()
    };
    item.binding.sensor_type = SensorType::Plugin;
    item.binding.plugin_sensor_id = "icon".to_owned();
    let items = [DisplayItem::HttpImage(item)];
    let text = |text: &str| snapshot([("icon".to_owned(), Value::Text(text.into()))]);
    for value in [
        "no picture today",
        "ftp://a/b.png",
        "plugin-image://lab/gone",
    ] {
        studio.snapshot = text(value);
        assert_eq!(pixel(&studio.loaded(&items), 2, 2), PLACEHOLDER, "{value}");
    }
    assert_eq!(studio.web.calls(), 0);
    studio.web.serve("http://a/b.png", solid(RED));
    studio.snapshot = text("http://a/b.png");
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), RED);
}

fn red_square() -> (Studio, DisplayItem) {
    let studio = Studio::new();
    studio.web.serve("http://a/red.png", solid(RED));
    let mut item = web_image("http://a/red.png");
    item.base.x = 60;
    (studio, DisplayItem::Image(item))
}

#[test]
fn a_video_that_cannot_be_played_is_reported_and_the_rest_is_drawn() {
    let (mut studio, red) = red_square();
    let mut stream = ImageItem::default();
    stream.image.image_type = ImageType::Rtsp;
    stream.image.rtsp_url = Some("rtsp://door/live".to_owned());
    // Not among the assets; without ffmpeg it is that which is reported.
    let clip = file_image("intro.MP4");
    let items = [DisplayItem::Image(stream), DisplayItem::Image(clip), red];
    let drawn = studio.loaded(&items);
    assert_eq!(pixel(&drawn, 62, 2), RED);
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    let errors = studio.renderer.take_image_errors();
    let sources: Vec<_> = errors.iter().map(|e| e.source.as_str()).collect();
    assert_eq!(sources.len(), 2, "{errors:?}");
    assert_eq!(sources[0], "rtsp://door/live");
    assert!(sources[1].ends_with("intro.MP4"), "{sources:?}");
}

#[test]
fn a_picture_cut_short_does_not_take_the_frame_away() {
    let (mut studio, red) = red_square();
    let mut broken = file_image("broken.png");
    broken.base.name = "broken".to_owned();
    let items = [DisplayItem::Image(broken), red];
    let drawn = studio.loaded(&items);
    assert_eq!(pixel(&drawn, 62, 2), RED);
    let names: Vec<_> = drawn.failures.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["broken"]);
    // Found at the load, so it reaches the log, and only once.
    let errors = studio.renderer.take_image_errors();
    assert!(errors[0].source.ends_with("broken.png"), "{errors:?}");
    assert_eq!(errors.len(), 1);
    assert_eq!(studio.draw(&items).failures.len(), 1);
    assert!(studio.renderer.take_image_errors().is_empty());
}

#[test]
fn an_element_too_large_to_hold_is_left_out() {
    let (mut studio, red) = red_square();
    let mut huge = file_image("alpha.png");
    (huge.image.width, huge.image.height) = (100_000, 100_000);
    let drawn = studio.loaded(&[DisplayItem::Image(huge), red]);
    assert_eq!(pixel(&drawn, 62, 2), RED);
    assert_eq!(drawn.failures.len(), 1);
}

/// A plugin that answers the same at every frame, with `bytes` in the buffer.
struct Answers(PluginFrame, usize);

impl PluginImageSource for Answers {
    fn frame(&self, _: &str, _: &str, pixels: &mut Vec<u8>) -> PluginFrame {
        *pixels = vec![255; self.1];
        self.0
    }
}

#[test]
fn a_plugin_image_without_a_frame_keeps_its_size_and_a_bad_one_is_reported() {
    let mut studio = Studio::new();
    let web = web_image("");
    let mut item = HttpImageItem {
        base: web.base,
        image: web.image,
        ..HttpImageItem::default()
    };
    (item.image.width, item.image.height) = (0, 0);
    item.image.layer = true;
    item.image.layer_color = "#FF00FF00".to_owned();
    item.binding.sensor_type = SensorType::Plugin;
    item.binding.plugin_sensor_id = "cam".to_owned();
    let items = [DisplayItem::HttpImage(item)];
    let address = Value::Text("plugin-image://lab/cam".into());
    studio.snapshot = snapshot([("cam".to_owned(), address)]);
    let (width, height) = (20, 10);
    let nothing = PluginFrame::Nothing { width, height };
    studio
        .renderer
        .set_plugin_images(Box::new(Answers(nothing, 0)));
    let drawn = studio.draw(&items);
    assert_eq!(pixel(&drawn, 19, 9), [0, 255, 0, 255]);
    assert_eq!(pixel(&drawn, 20, 10), BLACK);
    let short = PluginFrame::Picture { width, height };
    studio
        .renderer
        .set_plugin_images(Box::new(Answers(short, 12)));
    let errors: Vec<_> = studio.draw(&items).failures;
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].error, RenderError::Picture("copy"));
}
