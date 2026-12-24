//! Videos that cannot be played, and when the decoder of one is stopped.

#![allow(clippy::unwrap_used)]

mod chart_common;
mod common;
mod image_common;
mod video_common;

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use image_common::{GREEN, PLACEHOLDER, Studio, pixel};
use ip_model::{DisplayItem, ImageItem, ImageType};
use ip_render::ImageLoadError;
use video_common::{clip, ffmpeg, is_red, items, red, scratch};

const BOX: (i32, i32) = (20, 20);
const GREEN_LAYER: &str = "#FF00FF00";

/// The same elements with a layer of green over them.
fn layered(items: &[DisplayItem]) -> Vec<DisplayItem> {
    let mut items = items.to_vec();
    for item in &mut items {
        if let DisplayItem::Image(item) = item {
            item.image.layer = true;
            item.image.layer_color = GREEN_LAYER.to_owned();
        }
    }
    items
}

/// The one error of a video, after it has been drawn twice with its placeholder and no
/// element left out.
fn fails(studio: &mut Studio, items: &[DisplayItem]) -> ImageLoadError {
    let drawn = studio.loaded(items);
    assert!(drawn.failures.is_empty(), "{:?}", drawn.failures);
    assert_eq!(pixel(&drawn, 2, 2), PLACEHOLDER);
    let mut errors = studio.renderer.take_image_errors();
    studio.draw(items);
    assert!(studio.renderer.take_image_errors().is_empty());
    assert_eq!(errors.len(), 1, "{errors:?}");
    // The layer of an element goes over the placeholder of a failed video too.
    let drawn = studio.draw(&layered(items));
    assert_eq!(pixel(&drawn, 2, 2), GREEN);
    errors.remove(0)
}

#[test]
fn without_ffmpeg_a_video_shows_the_placeholder_and_says_why() {
    let file = scratch("no-ffmpeg").join("clip.mp4");
    fs::write(&file, b"never read").unwrap();
    let mut studio = Studio::new();
    studio.renderer.set_ffmpeg_folders(Vec::new());
    let error = fails(&mut studio, &items(&file, BOX));
    assert!(error.reason.contains("FFmpeg was not found"), "{error:?}");
    assert_eq!(error.source, file.to_string_lossy());
}

#[test]
fn a_file_that_is_no_video_or_is_not_there_is_reported() {
    if ffmpeg().is_none() {
        return;
    }
    let folder = scratch("unreadable");
    let (text, missing) = (folder.join("text.mp4"), folder.join("missing.mp4"));
    fs::write(&text, b"this is no video at all").unwrap();
    let mut studio = Studio::new();
    let error = fails(&mut studio, &items(&text, BOX));
    assert!(error.reason.contains("video"), "{error:?}");
    let error = fails(&mut studio, &items(&missing, BOX));
    assert!(error.reason.contains("does not exist"), "{error:?}");
}

#[test]
fn network_videos_and_streams_are_not_played_and_say_so() {
    let mut stream = ImageItem::default();
    (stream.base.x, stream.base.y) = (0, 0);
    (stream.image.width, stream.image.height) = BOX;
    stream.image.image_type = ImageType::Rtsp;
    stream.image.rtsp_url = Some("rtsp://door/live".to_owned());
    let web = image_common::web_image("http://a/clip.mp4?x=1");
    let mut studio = Studio::new();
    for item in [stream, web] {
        let error = fails(&mut studio, &[DisplayItem::Image(item)]);
        assert!(error.reason.contains("not played"), "{error:?}");
    }
    assert_eq!(studio.web.calls(), 0);
}

#[test]
fn a_video_put_right_is_played_once_it_is_invalidated() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let good = red(&ffmpeg, "replacement");
    let file = scratch("replaced").join("clip.mp4");
    fs::write(&file, b"broken").unwrap();
    let mut studio = Studio::new();
    let items = items(&file, BOX);
    fails(&mut studio, &items);
    fs::copy(good, &file).unwrap();
    studio.renderer.invalidate_image(&file.to_string_lossy());
    let drawn = studio.loaded(&items);
    assert!(is_red(pixel(&drawn, 2, 2)));
}

/// Not asked for 10 seconds, as long as a picture is kept.
#[cfg(target_os = "linux")]
#[test]
fn a_video_nobody_shows_is_stopped() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let (kept, hidden) = (red(&ffmpeg, "stopped"), red(&ffmpeg, "hidden"));
    let mut studio = Studio::new();
    for file in [&kept, &hidden] {
        let items = items(file, BOX);
        studio.loaded(&items);
        assert!(video_common::read_by_a_process(file));
    }
    let gone =
        |file: &std::path::Path| video_common::soon(|| !video_common::read_by_a_process(file));
    // Another frame, later, without them: only the one still shown goes on.
    let still = items(&kept, BOX);
    studio.at(9, &still);
    studio.at(11, &still);
    assert!(gone(&hidden));
    assert!(video_common::read_by_a_process(&kept));
    // And with no frame drawn at all.
    studio.renderer.drop_unused(Duration::from_secs(22));
    assert!(gone(&kept));
}

/// Dropping the renderer waits for its videos, those still being opened included: no
/// process of theirs is left, nor started later.
#[cfg(target_os = "linux")]
#[test]
fn a_dropped_renderer_leaves_no_process() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let (played, opening) = (red(&ffmpeg, "dropped"), red(&ffmpeg, "dropped-early"));
    let mut studio = Studio::new();
    studio.loaded(&items(&played, BOX));
    assert!(video_common::read_by_a_process(&played));
    studio.draw(&items(&opening, BOX));
    drop(studio);
    assert!(!video_common::read_by_a_process(&played));
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(1) {
        assert!(!video_common::read_by_a_process(&opening));
        thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn no_more_than_eight_videos_are_played_at_once() {
    let Some(ffmpeg) = ffmpeg() else { return };
    let good = red(&ffmpeg, "many");
    let folder = scratch("many-copies");
    let many: Vec<DisplayItem> = (0..9)
        .map(|at| {
            let file = folder.join(format!("{at}.mp4"));
            fs::copy(&good, &file).unwrap();
            DisplayItem::Image(clip(&file, BOX))
        })
        .collect();
    let mut studio = Studio::new();
    studio.loaded(&many);
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].source.ends_with("8.mp4"), "{errors:?}");
    assert!(errors[0].reason.contains("too many"), "{errors:?}");
    let drawn = studio.draw(&layered(&many[8..]));
    assert_eq!(pixel(&drawn, 2, 2), GREEN);
    // It is played once the others are gone.
    studio.at(11, &many[8..]);
    let drawn = studio.loaded(&many[8..]);
    assert!(is_red(pixel(&drawn, 2, 2)));
}
