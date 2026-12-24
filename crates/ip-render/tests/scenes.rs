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

use common::{Budget, context, data, full, mismatch, number, rows};
use ip_eval::Locale;
use ip_model::{Profile, read_display_items};
use ip_render::{Pixels, Renderer};
use ip_sensors::Snapshot;

/// Pixels allowed over the tolerance, by scene; 0 for those not listed.
const BUDGETS: [(&str, usize); 3] = [("fonts", 900), ("wrap", 3000), ("common", 250)];

fn render(row: &[String], renderer: &mut Renderer) -> Pixels {
    let profile = Profile {
        width: full(&row[1], &row[5]),
        height: full(&row[2], &row[5]),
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
        let budget = BUDGETS.iter().find(|(scene, _)| scene == name);
        let budget = Budget {
            pixels: budget.map_or(0, |(_, pixels)| *pixels),
            max_delta: u8::MAX,
        };
        failed.extend(mismatch("text", name, &actual, budget));
    }
    assert!(failed.is_empty(), "scenes that differ: {failed:?}");
}
