//! `LayoutLine` and `FinalizeLines`: line heights, baselines and alignment.

use super::block::Block;
use super::run::{GlyphRun, RunKind};
use super::{TextLayout, TextLine, TextRequest};

/// Places the runs one after the other and measures the line.
pub(super) fn layout_line(line: &mut TextLine) {
    let (mut x, mut trailing) = (0.0, 0.0);
    let (mut above, mut below) = (0.0_f32, 0.0_f32);
    for run in &mut line.runs {
        run.x = x;
        x += run.width;
        if run.kind == RunKind::TrailingWhitespace {
            trailing += run.width;
        }
        let (ascent, descent, leading) = run.vertical();
        above = above.max(-ascent + leading / 2.0);
        below = below.max(descent + leading / 2.0);
    }
    line.width = x - trailing;
    line.height = above + below;
    line.baseline = above;
}

impl Block {
    /// A new line under the others; the runs from `split` on are its trailing spaces.
    pub(super) fn add_line(&mut self, mut runs: Vec<GlyphRun>, split: usize) {
        for run in runs.iter_mut().skip(split) {
            run.kind = RunKind::TrailingWhitespace;
        }
        let mut line = TextLine {
            y: self.height,
            height: 0.0,
            baseline: 0.0,
            width: 0.0,
            runs,
        };
        layout_line(&mut line);
        self.height += line.height;
        self.lines.push(line);
    }

    /// Aligns the lines and moves the glyphs where they are painted.
    pub(super) fn finish(mut self, request: &TextRequest<'_>) -> TextLayout {
        let widths = self.lines.iter().map(|line| line.width);
        let measured_width = widths.fold(0.0, f32::max);
        let box_width = self.max_width.unwrap_or(measured_width);
        let centred = request.center_align && request.width > 0;
        for line in &mut self.lines {
            let shift = match (centred, request.right_align) {
                (true, _) => (box_width - line.width) / 2.0,
                (false, true) => box_width - line.width,
                (false, false) => 0.0,
            };
            let baseline = line.y + line.baseline;
            for run in &mut line.runs {
                run.x += shift;
                for place in &mut run.positions {
                    place.0 += run.x;
                    place.1 += baseline;
                }
            }
        }
        let ends_at_position = request.width == 0 && request.right_align;
        TextLayout {
            offset_x: if ends_at_position {
                -measured_width
            } else {
                0.0
            },
            measured_height: self.height,
            measured_width,
            lines: self.lines,
        }
    }
}
