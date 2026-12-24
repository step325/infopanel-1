//! A drawing the helper does not give costs that drawing only: what is already on screen
//! stays, and what may pass is asked again later. The helpers here are shell scripts.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use image_common::{BLACK, GREEN, PLACEHOLDER, RED, Studio, file_image, pixel};
use ip_model::DisplayItem;

fn folder() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

/// A helper that measures 1 by 1 at once and runs `sized` for a size, with `paint` to
/// answer a box of one color (blue, green, red and alpha as `printf` writes them). Each
/// run adds a line to `<name>.runs`.
fn fake(name: &str, sized: &str) -> (PathBuf, PathBuf) {
    let runs = folder().join(format!("{name}.runs"));
    let marks = folder().join(format!("{name}.mark"));
    let _ = fs::remove_file(&runs);
    let _ = fs::remove_file(&marks);
    let script = format!(
        "#!/bin/sh\nread -r kind width height\necho $kind $width $height >> '{}'\n\
         if [ $kind = measure ]; then\n\
         printf 'ok 1 1 0 0 0 0 0 0\\n'\nexit 0\nfi\n\
         MARK='{}'\n\
         paint() {{\nprintf \"ok 1 1 $width $height 0 0 0 0\\n\"\ni=0\n\
         while [ $i -lt $((width * height)) ]; do printf \"$1\"; i=$((i + 1)); done\n}}\n\
         {sized}\n",
        runs.display(),
        marks.display()
    );
    let program = folder().join(name);
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    (program, runs)
}

const PAINT_RED: &str = "paint '\\000\\000\\377\\377'";
const PAINT_GREEN: &str = "paint '\\000\\377\\000\\377'";

fn shown(name: &str, size: (i32, i32)) -> [DisplayItem; 1] {
    let file = folder().join(format!("{name}.svg"));
    let svg = format!("<svg><!--{}--></svg>", " ".repeat(512));
    fs::write(&file, svg).unwrap();
    let mut item = file_image(&file.to_string_lossy());
    item.image.relative_path = false;
    (item.image.width, item.image.height) = size;
    [DisplayItem::Image(item)]
}

fn studio(program: PathBuf) -> Studio {
    let mut studio = Studio::without_svg_reader();
    studio.renderer.set_svg_reader(program);
    studio
}

fn lines(runs: &Path) -> Vec<String> {
    let runs = fs::read_to_string(runs).unwrap();
    runs.lines().map(str::to_owned).collect()
}

#[test]
fn a_new_size_does_not_hold_the_frame() {
    // Red at 2 by 2 at once, green at any other size after three seconds.
    let sized = format!("if [ $width = 2 ]; then {PAINT_RED}; else sleep 3; {PAINT_GREEN}; fi");
    let (program, _) = fake("slow-size", &sized);
    let mut studio = studio(program);
    assert_eq!(pixel(&studio.loaded(&shown("slow", (2, 2))), 1, 1), RED);
    let items = shown("slow", (4, 4));
    let started = Instant::now();
    for _ in 0..3 {
        // Meanwhile the drawing there is, stretched.
        assert_eq!(pixel(&studio.draw(&items), 2, 2), RED);
    }
    assert!(started.elapsed() < Duration::from_secs(2));
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), GREEN);
}

/// Until the first drawing arrives the picture is still loading.
#[test]
fn the_placeholder_stays_until_the_first_drawing_arrives() {
    let (program, _) = fake("slow-first", &format!("sleep 3; {PAINT_RED}"));
    let mut studio = studio(program);
    let items = shown("first", (20, 10));
    studio.draw(&items);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), PLACEHOLDER);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), RED);
}

/// A size the helper refuses keeps the picture as it was, is said once and is not asked
/// again; after three such sizes none is.
#[test]
fn a_failed_size_is_not_tried_again_and_loses_nothing() {
    let sized = format!("if [ $width = 2 ]; then {PAINT_RED}; else echo 'error too much'; fi");
    let (program, runs) = fake("bad-size", &sized);
    let mut studio = studio(program);
    assert_eq!(pixel(&studio.loaded(&shown("bad", (2, 2))), 1, 1), RED);
    for (second, width) in [3, 3, 4, 5, 6, 7, 3].into_iter().enumerate() {
        let items = shown("bad", (width, 2));
        // Never ten seconds apart, or the picture would be dropped.
        studio.at(2 * second as u64, &items);
        studio.settle();
        assert_eq!(pixel(&studio.draw(&items), 1, 1), RED, "{width}");
        studio.settle();
    }
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert_eq!(errors[0].reason, "the SVG reader: too much");
    let expected = ["measure", "size 2 2", "size 3 2", "size 4 2", "size 5 2"];
    assert_eq!(lines(&runs), expected);
}

/// A helper killed from outside says nothing about the file: the same size is asked
/// again after a pause.
#[test]
fn a_drawing_that_may_pass_is_asked_again_after_a_pause() {
    let sized = format!(
        "if [ $width = 2 ]; then {PAINT_RED}\n\
         elif [ -e \"$MARK\" ]; then {PAINT_GREEN}\n\
         else : > \"$MARK\"; kill -9 $$; fi"
    );
    let (program, runs) = fake("killed-once", &sized);
    let mut studio = studio(program);
    assert_eq!(pixel(&studio.loaded(&shown("once", (2, 2))), 1, 1), RED);
    let items = shown("once", (4, 4));
    for second in [1, 2, 9] {
        studio.at(second, &items);
        studio.settle();
        assert_eq!(pixel(&studio.draw(&items), 2, 2), RED, "{second}");
    }
    assert_eq!(lines(&runs).len(), 3);
    studio.at(12, &items);
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), GREEN);
    assert_eq!(studio.renderer.take_image_errors().len(), 1);
}

/// With no drawing at all a refused one leaves nothing, not even the placeholder.
#[test]
fn a_picture_whose_only_size_fails_shows_nothing() {
    let (program, runs) = fake("never", "echo 'error too much'");
    let mut studio = studio(program);
    let items = shown("never", (20, 10));
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), BLACK);
    studio.at(9, &items);
    studio.settle();
    assert_eq!(studio.renderer.take_image_errors().len(), 1);
    assert_eq!(lines(&runs).len(), 2);
}
