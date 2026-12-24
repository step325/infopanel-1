//! A web SVG replaced while it is being drawn: what takes longer than the interval of
//! the downloads is still shown. The helper here is a shell script.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;
mod image_common;

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use image_common::shell::{folder, helper};
use image_common::{GREEN, RED, Studio, pixel, web_image};
use ip_model::DisplayItem;

const URL: &str = "http://example.test/replaced.svg";

/// A helper that measures at once and draws a box, red or green as the file says, only
/// once the gate of that color is there.
fn gated() -> (PathBuf, PathBuf) {
    helper(
        "gated",
        "if grep -q green; then color=green; paint_of='\\000\\377\\000\\377'\n\
         else color=red; paint_of='\\000\\000\\377\\377'; fi\n\
         echo $kind $color >> \"$RUNS\"\n\
         if [ $kind = measure ]; then measured; exit 0; fi\n\
         i=0\n\
         while [ ! -e \"$MARK.$color\" ] && [ $i -lt 1000 ]; do sleep 0.01; i=$((i + 1)); done\n\
         paint \"$paint_of\"",
    )
}

fn version(color: &str) -> Vec<u8> {
    format!("<svg><!--{color}{}--></svg>", " ".repeat(512)).into_bytes()
}

#[test]
fn a_drawing_on_its_way_is_shown_though_the_file_has_been_replaced() {
    let (program, runs) = gated();
    let open = |color: &str| fs::write(folder().join(format!("gated.mark.{color}")), "").unwrap();
    let mut studio = Studio::without_svg_reader();
    studio.renderer.set_svg_reader(program);
    studio.web.serve(URL, version("red"));
    let mut item = web_image(URL);
    (item.image.width, item.image.height) = (4, 4);
    item.image.refresh_interval = 1;
    let items = [DisplayItem::Image(item)];
    studio.draw(&items);
    studio.settle();
    // The first drawing is asked, and held at its gate.
    studio.draw(&items);
    studio.web.serve(URL, version("green"));
    studio.at(2, &items);
    let started = Instant::now();
    while !fs::read_to_string(&runs).unwrap().contains("measure green") {
        assert!(started.elapsed() < Duration::from_secs(4), "not measured");
        thread::sleep(Duration::from_millis(5));
    }
    // Time for that answer to arrive, then the frame that takes the new file.
    assert!(!studio.renderer.wait_for_images(Duration::from_secs(1)));
    studio.draw(&items);
    open("red");
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), RED);
    open("green");
    studio.settle();
    assert_eq!(pixel(&studio.draw(&items), 2, 2), GREEN);
}
