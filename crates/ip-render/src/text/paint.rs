//! `FontRun.Paint`: the glyphs, the underline under them and the strikeout over them.

use skia_safe::font::Edging;
use skia_safe::{Canvas, Color, Font, FontHinting, Paint, TextBlob, TextBlobBuilder};

use super::run::{GlyphRun, RunKind};
use super::{TextLayout, TextLine, TextRequest};

/// The font with the options of `TextPaintOptions.Default`.
fn font(run: &GlyphRun) -> Font {
    let mut font = Font::from_typeface(run.face.typeface.clone(), run.size);
    font.set_hinting(FontHinting::Normal);
    font.set_edging(Edging::AntiAlias);
    font.set_subpixel(true);
    font
}

fn blob(run: &GlyphRun, font: &Font) -> Option<TextBlob> {
    if run.glyphs.is_empty() {
        return None;
    }
    let mut builder = TextBlobBuilder::new();
    let (glyphs, positions) = builder.alloc_run_pos(font, run.glyphs.len(), None);
    glyphs.copy_from_slice(&run.glyphs);
    for (target, place) in positions.iter_mut().zip(&run.positions) {
        *target = (*place).into();
    }
    builder.make()
}

/// A line across the run, at least a pixel thick and without antialiasing.
fn rule(canvas: &Canvas, run: &GlyphRun, y: f32, thickness: Option<f32>, paint: &mut Paint) {
    paint.set_stroke_width(thickness.unwrap_or(1.0).max(1.0));
    canvas.draw_line((run.x, y), (run.x + run.width, y), paint);
}

fn paint_run(
    canvas: &Canvas,
    line: &TextLine,
    run: &GlyphRun,
    request: &TextRequest<'_>,
    color: Color,
) {
    let font = font(run);
    let Some(blob) = blob(run, &font) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    let metrics = font.metrics().1;
    let baseline = line.y + line.baseline;
    let text = run.kind == RunKind::Normal;
    if request.underline && text {
        let y = baseline + metrics.underline_position().unwrap_or(0.0);
        let thickness = metrics.underline_thickness();
        rule(canvas, run, y.max(baseline + 1.0), thickness, &mut paint);
    }
    canvas.draw_text_blob(&blob, (0.0, 0.0), &paint);
    if request.strikeout && text {
        let y = baseline + metrics.strikeout_position().unwrap_or(0.0);
        let thickness = metrics.strikeout_thickness();
        rule(canvas, run, y, thickness, &mut paint);
    }
}

/// Paints a laid out text with its top left corner at `origin`.
pub(super) fn paint(
    canvas: &Canvas,
    layout: &TextLayout,
    request: &TextRequest<'_>,
    color: Color,
    origin: (f32, f32),
) {
    canvas.save();
    canvas.translate(origin);
    for line in &layout.lines {
        let painted = line
            .runs
            .iter()
            .filter(|run| run.kind != RunKind::TrailingWhitespace);
        for run in painted {
            paint_run(canvas, line, run, request, color);
        }
    }
    canvas.restore();
}
