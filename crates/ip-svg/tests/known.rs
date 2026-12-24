//! Where the pictures differ from those of the original: every case of
//! `tools/oracle/svg-known`, drawn by `Svg.Skia` with the `DrawPicture` of the C#, against
//! what the helper draws. A case that stops differing, or one that starts, fails here, and
//! the list in `lib.rs` is to be changed with it.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;
mod look;

use std::fs;
use std::path::PathBuf;

use common::reader;
use ip_svg::Request;
use look::{BACKGROUND, CANVAS, composed, expected, unmatched};

/// The cases known to differ, as `lib.rs` says. All the others look alike.
const DIFFERENT: &[&str] = &[
    "a_display_none_sheet",
    "alpha_in_eight_digits",
    "animate_at_its_start",
    "baseline_sub",
    "color_in_four_digits",
    "color_matrix_constant",
    "color_matrix_constant_srgb",
    "context_stroke",
    "css_geometry_sheet",
    "css_geometry_style",
    "declares_utf16",
    "direction_rtl",
    "drop_shadow",
    "drop_shadow_beside",
    "ellipse_with_one_radius",
    "far_outside",
    "font_shorthand_quoted",
    "font_size_em",
    "font_size_keyword",
    "font_size_percent",
    "image_rendering_speed",
    "important",
    "mask_type_alpha",
    "nested_display_none_sheet",
    "pattern_transform",
    "picture_with_wrong_checksums",
    "root_display_none_sheet",
    "root_view_box_of_five",
    "small_caps",
    "use_of_hidden_symbol_sheet",
    "writing_mode_tb",
    "xml_1_1",
];

#[test]
fn what_differs_from_the_original_is_what_is_said_observed() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/known");
    let mut names: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .filter_map(|entry| entry.unwrap().file_name().into_string().ok())
        .filter_map(|name| name.strip_suffix(".svg").map(str::to_owned))
        .collect();
    names.sort();
    assert!(names.len() >= 60, "{}", names.len());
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

/// Inside a shape there is nothing to antialias: a color or an opacity a few levels off
/// is another one.
#[test]
fn a_flat_area_of_another_color_is_seen() {
    let shape = |level: u8| {
        let at = |i: i32| (10..30).contains(&(i % CANVAS.0)) && (10..30).contains(&(i / CANVAS.0));
        let pixel = |i| if at(i) { [level, 0, 0] } else { BACKGROUND };
        (0..CANVAS.0 * CANVAS.1).map(pixel).collect::<Vec<_>>()
    };
    assert_eq!(unmatched(&shape(200), &shape(203)), 0);
    assert!(unmatched(&shape(200), &shape(160)) > 24);
}
