//! The cache of the images and the web images, as `Cache.cs` keeps them, with the two
//! rules of the Linux port for a download that fails: the good picture stays, and the
//! next attempt waits at least ten seconds.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::time::Duration;

use image_common::{BLACK, BLUE, GREEN, PLACEHOLDER, RED, Studio, assets, pixel, solid, web_image};
use ip_model::{DisplayItem, GaugeImage, GaugeItem};
use ip_render::Renderer;

const URL: &str = "http://camera.local/picture.png";

fn refreshing(seconds: i32) -> [DisplayItem; 1] {
    let mut item = web_image(URL);
    item.image.refresh_interval = seconds;
    [DisplayItem::Image(item)]
}

#[test]
fn a_placeholder_is_shown_until_the_image_arrives_observed() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = [DisplayItem::Image(web_image(URL))];
    let first = studio.draw(&items);
    assert_eq!(pixel(&first, 2, 2), PLACEHOLDER);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), RED);
    assert_eq!(studio.web.calls(), 1);
}

#[test]
fn a_failed_load_keeps_no_placeholder_and_still_draws_the_layer_deduced() {
    let mut studio = Studio::new();
    let plain = web_image(URL);
    let mut layered = web_image(URL);
    layered.base.x = 40;
    layered.image.layer = true;
    layered.image.layer_color = "#FF00FF00".to_owned();
    let items = [DisplayItem::Image(plain), DisplayItem::Image(layered)];
    let drawn = studio.loaded(&items);
    assert_eq!(pixel(&drawn, 2, 2), BLACK);
    assert_eq!(pixel(&drawn, 42, 2), GREEN);
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].source, URL);
    assert!(studio.renderer.take_image_errors().is_empty());
}

#[test]
fn a_failed_load_is_not_tried_again_while_the_element_asks() {
    let mut studio = Studio::new();
    let items = [DisplayItem::Image(web_image(URL))];
    studio.loaded(&items);
    for seconds in [9, 18, 27, 36] {
        studio.at(seconds, &items);
        studio.settle();
    }
    assert_eq!(studio.web.calls(), 1);
}

#[test]
fn an_image_nobody_asks_for_is_dropped_after_ten_seconds() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = [DisplayItem::Image(web_image(URL))];
    studio.loaded(&items);
    studio.at(9, &items);
    studio.at(18, &[]);
    assert_eq!(pixel(&studio.at(18, &items), 2, 2), RED);
    studio.at(28, &[]);
    assert_eq!(pixel(&studio.at(28, &items), 2, 2), PLACEHOLDER);
    studio.settle();
    assert_eq!(studio.web.calls(), 2);
}

#[test]
fn a_web_image_is_fetched_again_every_interval_and_survives_a_failure() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = refreshing(5);
    studio.loaded(&items);
    studio.web.serve(URL, solid(BLUE));
    studio.at(4, &items);
    studio.settle();
    assert_eq!(studio.web.calls(), 1);
    // The old picture stays on the frame that asks for the new one.
    assert_eq!(pixel(&studio.at(5, &items), 2, 2), RED);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), BLUE);
    studio.web.fail(URL);
    studio.at(10, &items);
    studio.settle();
    assert_eq!(studio.web.calls(), 3);
    assert_eq!(pixel(&studio.draw(&items), 2, 2), BLUE);
    assert_eq!(studio.renderer.take_image_errors().len(), 1);
    // Not before ten seconds after a failure.
    studio.at(15, &items);
    studio.at(19, &items);
    studio.settle();
    assert_eq!(studio.web.calls(), 3);
    studio.at(20, &items);
    studio.settle();
    assert_eq!(studio.web.calls(), 4);
}

#[test]
fn a_download_cut_short_keeps_the_good_picture() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = refreshing(5);
    studio.loaded(&items);
    // A PNG whose header is there and half of whose pixels are not.
    let file = assets().join("00000000-0000-0000-0000-000000000000/broken.png");
    studio.web.serve(URL, std::fs::read(file).unwrap());
    studio.at(5, &items);
    studio.settle();
    let drawn = studio.draw(&items);
    assert_eq!(pixel(&drawn, 2, 2), RED);
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    assert_eq!(studio.renderer.take_image_errors().len(), 1);
}

#[test]
fn a_first_load_that_failed_is_tried_again_at_each_interval() {
    let mut studio = Studio::new();
    let items = refreshing(2);
    studio.loaded(&items);
    studio.at(2, &items);
    studio.settle();
    assert_eq!(studio.web.calls(), 2);
    studio.web.serve(URL, solid(RED));
    studio.at(4, &items);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), RED);
}

#[test]
fn the_images_of_a_gauge_never_expire() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let mut gauge = GaugeItem::default();
    (gauge.base.x, gauge.base.y) = (0, 0);
    gauge.images = vec![GaugeImage::Image(web_image(URL))];
    let items = [DisplayItem::Gauge(gauge)];
    studio.loaded(&items);
    studio.at(100, &[]);
    assert_eq!(pixel(&studio.at(100, &items), 1, 1), RED);
    assert_eq!(studio.web.calls(), 1);
}

#[test]
fn an_invalidated_image_is_loaded_again() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = [DisplayItem::Image(web_image(URL))];
    studio.loaded(&items);
    studio.web.serve(URL, solid(BLUE));
    studio.renderer.invalidate_image(URL);
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), BLUE);
}

#[test]
fn without_a_network_a_web_image_is_a_failed_load() {
    let mut studio = Studio::new();
    studio.renderer = Renderer::new();
    let drawn = studio.loaded(&[DisplayItem::Image(web_image(URL))]);
    assert_eq!(pixel(&drawn, 2, 2), BLACK);
    assert_eq!(studio.renderer.take_image_errors().len(), 1);
}

/// `TouchProfileImages` of the previews: what a frame asked for is kept while no frame
/// asks for it.
#[test]
fn a_picture_kept_outlives_the_ten_seconds_of_one_nobody_asks_for() {
    let mut studio = Studio::new();
    studio.web.serve(URL, solid(RED));
    let items = [DisplayItem::Image(web_image(URL))];
    studio.loaded(&items);
    studio.renderer.start_noting();
    studio.draw(&items);
    let asked = studio.renderer.take_noted();
    for seconds in [8, 16, 24] {
        let now = Duration::from_secs(seconds);
        studio.renderer.keep_pictures(&asked, now);
        studio.renderer.drop_unused(now);
    }
    assert_eq!(pixel(&studio.at(30, &items), 2, 2), RED);
    assert_eq!(studio.web.calls(), 1, "loaded once");
}
