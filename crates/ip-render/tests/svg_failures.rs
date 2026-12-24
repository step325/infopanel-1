//! A drawing the helper does not give costs that drawing only: what is already on screen
//! stays, and what may pass is asked again later. The helpers here are shell scripts.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use image_common::shell::{folder, helper};
use image_common::{BLACK, GREEN, PLACEHOLDER, RED, Studio, file_image, pixel};
use ip_model::DisplayItem;

/// A helper that runs `measure` when asked a measure and `sized` for a size. Each run
/// adds a line to `<name>.runs`.
fn faulty(name: &str, measure: &str, sized: &str) -> (PathBuf, PathBuf) {
    let body = format!(
        "echo $kind $width $height >> \"$RUNS\"\n\
         if [ $kind = measure ]; then\n{measure}\nexit 0\nfi\n{sized}"
    );
    helper(name, &body)
}

fn fake(name: &str, sized: &str) -> (PathBuf, PathBuf) {
    faulty(name, "measured", sized)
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

/// The first look at a file fails for the same reasons as a drawing: it is asked again
/// too, after pauses that double.
#[test]
fn a_measure_that_may_pass_is_asked_again_after_pauses() {
    // Killed from outside the first two times.
    let measure = "if [ -e \"$MARK.2\" ]; then measured\n\
                   elif [ -e \"$MARK.1\" ]; then : > \"$MARK.2\"; kill -9 $$\n\
                   else : > \"$MARK.1\"; kill -9 $$; fi";
    let (program, runs) = faulty("measure-killed", measure, PAINT_RED);
    let mut studio = studio(program);
    let items = shown("unmeasured", (20, 10));
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), BLACK);
    // Never ten seconds apart, or the picture would be dropped.
    for (second, expected) in [(9, 1), (10, 2), (19, 2), (28, 2), (29, 2)] {
        studio.at(second, &items);
        studio.settle();
        studio.draw(&items);
        assert_eq!(lines(&runs).len(), expected, "{second}");
    }
    studio.at(30, &items);
    studio.settle();
    assert_eq!(pixel(&studio.loaded(&items), 2, 2), RED);
    assert_eq!(studio.renderer.take_image_errors().len(), 2);
}

/// What the helper refuses to measure is never asked again.
#[test]
fn a_refused_measure_is_not_asked_again() {
    let (program, runs) = faulty("unmeasurable", "echo 'error not an SVG'", PAINT_RED);
    let mut studio = studio(program);
    let items = shown("refused", (20, 10));
    studio.loaded(&items);
    for step in 1..100 {
        studio.at(9 * step, &items);
        studio.settle();
    }
    assert_eq!(lines(&runs).len(), 1);
}
