//! Whole scenes against the PNG the oracle draws with the original text functions.
//!
//! A pixel differs when a channel is more than 2 levels away. Most scenes are identical
//! to the reference; three have a budget of differing pixels. The cause is not in the
//! layout, which `layout.rs` checks glyph by glyph: SkiaSharp 3.119.2 (Skia 119) and
//! `skia-safe` 0.159.0 (Skia 159), both on the FreeType of the system, hint some glyphs
//! differently. The same `draw_str` call differs at 20 px and 10.64 px with hinting,
//! and is identical without hinting or at 26.6 px. The budgets are those measured, plus
//! a fifth: small text in `fonts` and `common`, CJK (CFF) glyphs in `fonts` and `wrap`.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use std::fs;

use common::{context, data, number, rows};
use ip_eval::Locale;
use ip_model::{Profile, read_display_items};
use ip_render::{Pixels, Renderer, compare};
use ip_sensors::Snapshot;

const CHANNEL_TOLERANCE: u8 = 2;

/// Pixels allowed over the tolerance, by scene; 0 for those not listed.
const BUDGETS: [(&str, usize); 3] = [("fonts", 900), ("wrap", 3000), ("common", 250)];

fn render(row: &[String], renderer: &mut Renderer) -> Pixels {
    let profile = Profile {
        width: number(&row[1]),
        height: number(&row[2]),
        background_color: row[3].clone(),
        font_scale: number(&row[4]),
        ..Profile::default()
    };
    let bytes = fs::read(data(&format!("{}.xml", row[0]))).unwrap();
    let items = read_display_items(&bytes).unwrap().items;
    let (snapshot, locale) = (Snapshot::default(), Locale::INVARIANT);
    let mut frame_context = context(&snapshot, &locale);
    frame_context.scale = number(&row[5]);
    frame_context.utc_millis = number(&row[6]);
    let rendered = renderer.render(&profile, &items, &frame_context).unwrap();
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    Pixels::from_frame(&rendered.frame).unwrap()
}

#[test]
fn every_scene_looks_like_the_oracle_observed() {
    let mut renderer = Renderer::new();
    let mut failed = Vec::new();
    for row in rows("scenes.tsv") {
        let name = &row[0];
        let actual = render(&row, &mut renderer);
        let png = fs::read(data(&format!("{name}.png"))).unwrap();
        let reference = Pixels::from_png(&png).unwrap();
        let comparison = compare(&reference, &actual, CHANNEL_TOLERANCE).unwrap();
        println!(
            "{name}: max {}, mean {:.4}, over tolerance {}",
            comparison.max_delta, comparison.mean_delta, comparison.different
        );
        let budget = BUDGETS.iter().find(|(scene, _)| scene == name);
        if comparison.different > budget.map_or(0, |(_, pixels)| *pixels) {
            let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
            let actual_png = folder.join(format!("{name}-actual.png"));
            fs::write(actual_png, actual.to_png().unwrap()).unwrap();
            let diff = comparison.diff.to_png().unwrap();
            fs::write(folder.join(format!("{name}-diff.png")), diff).unwrap();
            failed.push(format!("{name} ({})", folder.display()));
        }
    }
    assert!(failed.is_empty(), "scenes that differ: {failed:?}");
}
