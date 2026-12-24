//! What SVG files can make the program hold, in a process of its own: its peak memory is
//! that of these pictures only.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;
mod image_common;

use std::fs;
use std::path::Path;

use image_common::{BLUE, Studio, file_image, pixel};
use ip_model::DisplayItem;

/// Peak resident memory of this process, in KiB.
fn peak() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("VmHWM:"));
    let number = line.unwrap().split_whitespace().nth(1);
    number.unwrap().parse().unwrap()
}

/// Ten files of a few hundred bytes with a view box of 4096 by 4096, each 64 MiB at its
/// natural size: what is held is what is shown.
#[test]
fn large_view_boxes_shown_small_cost_what_is_shown() {
    let square = "<rect width=\"4096\" height=\"4096\" fill=\"#0000ff\"/>";
    let items: Vec<DisplayItem> = (0..10)
        .map(|i| {
            let svg = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4096\" height=\"4096\">\
                 <!--{}-->{square}</svg>",
                " ".repeat(512),
            );
            let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("large{i}.svg"));
            fs::write(&file, svg).unwrap();
            let mut item = file_image(&file.to_string_lossy());
            item.image.relative_path = false;
            item.base.x = 6 * i;
            (item.image.width, item.image.height) = (4, 4);
            DisplayItem::Image(item)
        })
        .collect();
    let mut studio = Studio::new();
    studio.draw(&[]);
    let before = peak();
    let drawn = studio.loaded(&items);
    for i in 0..10 {
        assert_eq!(pixel(&drawn, 6 * i + 2, 2), BLUE, "{i}");
    }
    let grown = peak() - before;
    println!("grew by {grown} KiB");
    assert!(grown < 96 * 1024, "{grown} KiB");
}
