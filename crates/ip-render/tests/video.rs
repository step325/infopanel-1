//! A video file in an image element: its picture, its size and the control bar.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;
mod video_common;

use std::thread;
use std::time::Duration;

use common::context;
use image_common::{BLACK, PLACEHOLDER, Studio, pixel};
use ip_eval::Locale;
use ip_model::{DisplayItem, Profile};
use ip_render::{Decorations, Pixels, Rendered, Renderer};
use ip_sensors::Snapshot;
use video_common::{clip, ffmpeg, is_red, items, moving, red};

#[test]
fn a_video_file_is_drawn_stretched_into_its_box() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let file = red(&ffmpeg, "stretched");
    let mut studio = Studio::new();
    let drawn = studio.loaded(&items(&file, (40, 20)));
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    assert!(is_red(pixel(&drawn, 1, 1)), "{:?}", pixel(&drawn, 1, 1));
    assert!(is_red(pixel(&drawn, 38, 18)));
    assert_eq!(pixel(&drawn, 41, 1), BLACK);
    assert_eq!(pixel(&drawn, 1, 21), BLACK);
    assert!(studio.renderer.take_image_errors().is_empty());
}

#[test]
fn before_its_first_frame_a_video_shows_the_placeholder() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let file = red(&ffmpeg, "not-yet");
    let mut studio = Studio::new();
    let mut item = clip(&file, (40, 20));
    // No layer while it is only being opened.
    item.image.layer = true;
    "#FF00FF00".clone_into(&mut item.image.layer_color);
    let drawn = studio.draw(&[DisplayItem::Image(item)]);
    assert_eq!(pixel(&drawn, 2, 2), PLACEHOLDER);
}

/// The element takes the size of the video, times its scale.
#[test]
fn a_video_without_a_size_is_as_large_as_it_is() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let file = red(&ffmpeg, "natural");
    let mut item = clip(&file, (0, 0));
    item.image.scale = 50;
    let id = item.base.id;
    let items = [DisplayItem::Image(item)];
    let mut studio = Studio::new();
    let drawn = studio.loaded(&items);
    assert!(is_red(pixel(&drawn, 30, 22)));
    assert_eq!(pixel(&drawn, 33, 1), BLACK);
    assert_eq!(pixel(&drawn, 1, 25), BLACK);
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let profile = Profile::default();
    let measured = studio
        .renderer
        .measure(&profile, &items, &context(&snapshot, &locale))
        .unwrap();
    assert_eq!((measured[&id].right, measured[&id].bottom), (32.0, 24.0));
}

#[test]
fn a_video_goes_on_past_its_end() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let items = items(&moving(&ffmpeg, "looping"), (64, 40));
    let mut studio = Studio::new();
    studio.loaded(&items);
    // Twice its length.
    thread::sleep(Duration::from_secs(2));
    let first = studio.draw(&items).frame;
    let changed = video_common::soon(|| studio.draw(&items).frame.data() != first.data());
    assert!(changed, "the picture stands still");
}

fn drawn_with(renderer: &mut Renderer, items: &[DisplayItem], preview: bool) -> Rendered {
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let profile = Profile {
        width: 100,
        height: 80,
        ..Profile::default()
    };
    let mut frame_context = context(&snapshot, &locale);
    frame_context.charts.preview = preview;
    renderer.render(&profile, items, &frame_context).unwrap()
}

#[test]
fn the_bar_is_drawn_when_asked_for_and_never_in_a_preview() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let file = red(&ffmpeg, "bar");
    let mut renderer = Renderer::new();
    let mut shown = clip(&file, (100, 80));
    shown.image.show_panel = true;
    let (plain, shown) = (items(&file, (100, 80)), [DisplayItem::Image(shown)]);
    drawn_with(&mut renderer, &plain, false);
    assert!(renderer.wait_for_images(Duration::from_secs(20)));
    // The red of the video, at the top and at the bottom of the element.
    let at = |drawn: &Rendered, y: usize| {
        let at = (y * 100 + 50) * 4;
        <[u8; 4]>::try_from(&drawn.frame.data()[at..at + 4]).unwrap()
    };
    let without = drawn_with(&mut renderer, &plain, false);
    assert!(is_red(at(&without, 75)));
    let with = drawn_with(&mut renderer, &shown, false);
    assert!(is_red(at(&with, 10)));
    assert!(!is_red(at(&with, 75)), "{:?}", at(&with, 75));
    let preview = drawn_with(&mut renderer, &shown, true);
    assert!(is_red(at(&preview, 75)));
}

#[test]
fn a_still_picture_waits_for_the_first_frame_of_a_video() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let file = red(&ffmpeg, "still");
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let profile = Profile {
        width: 100,
        height: 40,
        ..Profile::default()
    };
    let output = video_common::scratch("still").join("frame.png");
    let failures = Renderer::new()
        .save_png(
            &profile,
            &items(&file, (100, 40)),
            &context(&snapshot, &locale),
            &Decorations::default(),
            &output,
            Duration::from_secs(20),
        )
        .unwrap();
    assert!(failures.is_empty(), "{failures:?}");
    let saved = Pixels::from_png(&std::fs::read(output).unwrap()).unwrap();
    assert!(is_red(<[u8; 4]>::try_from(&saved.data()[0..4]).unwrap()));
}
