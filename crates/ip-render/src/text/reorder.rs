//! `LayoutLineLTR` and `LayoutLineRTL` of RichTextKit: where each run of a line goes.

use super::run::{GlyphRun, RunKind};

/// The runs from left to right of the paragraph: a stretch that reads against it turns
/// around. Only the two directions count, not how deep the levels are nested.
fn placing_order(runs: &[GlyphRun], base_rtl: bool) -> Vec<usize> {
    let mut order = Vec::with_capacity(runs.len());
    for stretch in runs.chunk_by(|run, next| run.rtl == next.rtl) {
        let indices = order.len()..order.len() + stretch.len();
        match stretch.first() {
            Some(first) if first.rtl != base_rtl => order.extend(indices.rev()),
            _ => order.extend(indices),
        }
    }
    order
}

/// Sets `x` of every run and returns the width of the line without its trailing spaces.
/// A right to left paragraph fills from the right, so its trailing spaces are left of
/// the line.
pub(super) fn place(runs: &mut [GlyphRun], base_rtl: bool) -> f32 {
    let (mut pen, mut trailing) = (0.0, 0.0);
    for index in placing_order(runs, base_rtl) {
        let run = &mut runs[index];
        if base_rtl {
            pen -= run.width;
            run.x = pen;
        } else {
            run.x = pen;
            pen += run.width;
        }
        if run.kind == RunKind::TrailingWhitespace {
            trailing += run.width;
        }
    }
    if !base_rtl {
        return pen - trailing;
    }
    let width = -pen - trailing;
    runs.iter_mut().for_each(|run| run.x += width);
    width
}
