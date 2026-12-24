//! Where the pictures differ from those of the original: every case of
//! `tools/oracle/svg-known`, drawn by `Svg.Skia` with the `DrawPicture` of the C#, against
//! what the helper draws. A case that stops differing, or one that starts, fails here, and
//! the list in `lib.rs` is to be changed with it.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::fs;
use std::path::PathBuf;

use common::reader;
use ip_svg::{Picture, Request};

/// The canvas of the oracle, its background and where the box is on it.
const CANVAS: (i32, i32) = (100, 80);
const BACKGROUND: [u8; 3] = [0x10, 0x14, 0x18];
const PLACE: (i32, i32) = (30, 20);

/// The cases known to differ, as `lib.rs` says. All the others look alike.
const DIFFERENT: &[&str] = &[
    "alpha_in_eight_digits",
    "baseline_sub",
    "color_matrix_constant",
    "color_matrix_constant_srgb",
    "context_stroke",
    "css_geometry_sheet",
    "css_geometry_style",
    "declares_utf16",
    "direction_rtl",
    "drop_shadow",
    "drop_shadow_beside",
    "far_outside",
    "important",
    "picture_with_wrong_checksums",
    "root_view_box_of_five",
    "small_caps",
    "writing_mode_tb",
    "xml_1_1",
];

/// Red, green and blue of the canvas of the oracle.
fn expected(file: &PathBuf) -> Vec<[u8; 3]> {
    let decoder = png::Decoder::new(std::io::BufReader::new(fs::File::open(file).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    assert_eq!((info.width as i32, info.height as i32), CANVAS);
    let step = info.color_type.samples();
    let pixels = data[..info.buffer_size()].chunks_exact(step);
    pixels.map(|p| [p[0], p[1], p[2]]).collect()
}

/// The picture over the background, where the program would put it.
fn composed(picture: &Picture) -> Vec<[u8; 3]> {
    let mut canvas = vec![BACKGROUND; (CANVAS.0 * CANVAS.1) as usize];
    let [left, top, ..] = picture.margins.map(|margin| margin as i32);
    let width = picture.width() as usize;
    for (at, pixel) in picture.pixels.as_chunks::<4>().0.iter().enumerate() {
        let x = PLACE.0 - left + (at % width) as i32;
        let y = PLACE.1 - top + (at / width) as i32;
        if (0..CANVAS.0).contains(&x) && (0..CANVAS.1).contains(&y) {
            let under = &mut canvas[(y * CANVAS.0 + x) as usize];
            let left_of = 255 - u32::from(pixel[3]);
            for channel in 0..3 {
                // Premultiplied BGRA over an opaque color.
                let over = u32::from(pixel[2 - channel]);
                let value = over + (u32::from(under[channel]) * left_of + 127) / 255;
                under[channel] = value.min(255) as u8;
            }
        }
    }
    canvas
}

/// How many pixels of `one` have nothing like them within one pixel in `other`: edges
/// antialiased otherwise do not count, shapes, colors and places do.
fn unmatched(one: &[[u8; 3]], other: &[[u8; 3]]) -> usize {
    let near = |a: [u8; 3], b: [u8; 3]| (0..3).all(|c| a[c].abs_diff(b[c]) <= 48);
    let found = |at: usize| {
        let (x, y) = (at as i32 % CANVAS.0, at as i32 / CANVAS.0);
        (-1..=1).any(|down| {
            (-1..=1).any(|across| {
                let (x, y) = (x + across, y + down);
                let inside = (0..CANVAS.0).contains(&x) && (0..CANVAS.1).contains(&y);
                inside && near(one[at], other[(y * CANVAS.0 + x) as usize])
            })
        })
    };
    (0..one.len()).filter(|&at| !found(at)).count()
}

#[test]
fn what_differs_from_the_original_is_what_is_said_observed() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/known");
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
        .filter_map(|name| name.strip_suffix(".svg").map(str::to_owned))
        .collect();
    names.sort();
    assert!(names.len() >= 39, "{}", names.len());
    let mut wrong = Vec::new();
    for name in &names {
        let bytes = fs::read(folder.join(format!("{name}.svg"))).unwrap();
        let oracle = expected(&folder.join(format!("{name}.png")));
        let drawn = reader().draw(&bytes, Request::Natural);
        let apart = drawn.as_ref().map(|picture| {
            let ours = composed(picture);
            unmatched(&oracle, &ours) + unmatched(&ours, &oracle)
        });
        println!("{name}: {apart:?}");
        // A file that is not drawn differs where the original drew something.
        let blank = oracle.iter().all(|&pixel| pixel == BACKGROUND);
        // The letters of two renderers leave a few pixels apart on their thin parts.
        let differs = apart.map_or(!blank, |apart| apart > 24);
        if differs != DIFFERENT.contains(&name.as_str()) {
            wrong.push(name.clone());
        }
    }
    assert!(wrong.is_empty(), "not as said: {wrong:?}");
}
