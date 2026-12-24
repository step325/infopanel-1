//! An SVG is drawn by the helper at the size each element shows it at. Until that arrives
//! the frame shows the picture it has, stretched, and never waits.

#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::path::{Path, PathBuf};

#[cfg(unix)]
use image_common::BLACK;
use image_common::{BLUE, Studio, file_image, pixel, svg_reader};
use ip_model::DisplayItem;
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

/// Each of three sizes is what a drawing at that size is, not an enlargement.
#[test]
fn a_picture_shown_at_three_sizes_is_sharp_at_each() {
    let circle = "<circle cx=\"5\" cy=\"5\" r=\"4.5\" fill=\"#0000ff\"/>";
    let file = svg("circle.svg", "width=\"10\" height=\"10\"", circle);
    let places = [(0, (10, 10)), (12, (38, 38)), (52, (44, 22))];
    let items = places.map(|(x, size)| shown_at(&file, x, size));
    let mut studio = Studio::new();
    let drawn = studio.loaded(&items);
    let bytes = std::fs::read(&file).unwrap();
    for (x, (width, height)) in places {
        let asked = Request::Size(width as u32, height as u32);
        let direct = Reader::new(svg_reader()).draw(&bytes, asked).unwrap();
        let mut apart = 0;
        for row in 0..height as usize {
            for column in 0..width as usize {
                let at = (row * width as usize + column) * 4;
                let found = pixel(&drawn, x as usize + column, row);
                // Over black, a premultiplied color is the color seen.
                let far = (0..3).any(|c| found[c].abs_diff(direct.pixels[at + c]) > 2);
                apart += usize::from(far);
            }
        }
        assert_eq!(apart, 0, "{width}x{height}");
    }
}

/// A helper that draws a red pixel of 1 by 1 at once, and does `sized` for a size. Each
/// run adds a line to `<name>.runs`.
#[cfg(unix)]
fn fake(name: &str, sized: &str) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let runs = folder.join(format!("{name}.runs"));
    let _ = std::fs::remove_file(&runs);
    let script = format!(
        "#!/bin/sh\nread -r kind width height\necho $kind $width $height >> '{}'\n\
         if [ $kind = natural ]; then\n\
         printf 'ok 1 1 1 1 0 0 0 0\\n\\000\\000\\377\\377'\nexit 0\nfi\n{sized}\n",
        runs.display()
    );
    let program = folder.join(name);
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    (program, runs)
}

#[cfg(unix)]
#[test]
fn a_new_size_does_not_hold_the_frame() {
    use std::time::{Duration, Instant};
    // Green, 2 by 2, after three seconds.
    let green = "sleep 3\nprintf 'ok 1 1 2 2 0 0 0 0\\n'\n\
                 for i in 1 2 3 4; do printf '\\000\\377\\000\\377'; done";
    let (program, _) = fake("slow-size", green);
    let file = svg("slow.svg", "width=\"1\" height=\"1\"", "");
    let items = [shown_at(&file, 0, (2, 2))];
    let mut studio = Studio::without_svg_reader();
    studio.renderer.set_svg_reader(program);
    studio.draw(&items);
    studio.settle();
    let started = Instant::now();
    for _ in 0..3 {
        // Meanwhile the natural picture, stretched.
        assert_eq!(pixel(&studio.draw(&items), 1, 1), [0, 0, 255, 255]);
    }
    assert!(started.elapsed() < Duration::from_secs(2));
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 1, 1), [0, 255, 0, 255]);
}

/// A size the helper cannot draw leaves the picture without an image, said once, and no
/// frame and no other size asks again.
#[cfg(unix)]
#[test]
fn a_failed_size_is_not_tried_again() {
    let (program, runs) = fake("bad-size", "echo 'error too much'");
    let file = svg("bad.svg", "width=\"1\" height=\"1\"", "");
    let mut studio = Studio::without_svg_reader();
    studio.renderer.set_svg_reader(program);
    let items = [shown_at(&file, 0, (2, 2))];
    assert_eq!(pixel(&studio.loaded(&items), 1, 1), BLACK);
    for second in 1..5 {
        let items = [shown_at(&file, 0, (2 + second, 2))];
        studio.now = std::time::Duration::from_secs(second as u64);
        assert_eq!(pixel(&studio.draw(&items), 0, 0), BLACK);
        studio.settle();
    }
    let errors = studio.renderer.take_image_errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].reason, "the SVG reader: too much");
    let runs = std::fs::read_to_string(runs).unwrap();
    assert_eq!(runs.lines().collect::<Vec<_>>(), ["natural", "size 2 2"]);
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
