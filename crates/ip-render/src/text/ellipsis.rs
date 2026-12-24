//! `AdornLineWithEllipsis`: cuts the last line until the three dots fit.

use super::block::Block;
use super::lines::layout_line;
use super::run::{GlyphRun, RunKind};
use super::shape::{Piece, ellipsis, pitch, shape};
use super::{FontLibrary, TextLine};
use crate::RenderError;

const ELLIPSIS: &str = "…";

/// Removes `excess` pixels from the end of the line, whole runs first.
fn remove(line: &mut TextLine, mut excess: f32) {
    while excess > 0.0 {
        let Some(mut run) = line.runs.pop() else {
            return;
        };
        if run.width < excess {
            excess -= run.width;
            continue;
        }
        let position = run.break_position(run.width - excess, false);
        if position != run.start {
            if position < run.end() {
                run.split_off(position);
            }
            line.runs.push(run);
        }
        return;
    }
}

impl FontLibrary {
    fn ellipsis_run(&mut self, block: &Block) -> Result<GlyphRun, RenderError> {
        let base = self.face(&block.mapped)?;
        let span = self.spans(ELLIPSIS, &block.mapped).pop();
        let typeface = span.map_or_else(|| block.mapped.clone(), |span| span.typeface);
        let face = self.face(&typeface)?;
        let piece = Piece {
            characters: &[u32::from('…')],
            start: 0,
            pitch: pitch(&face, &base),
            rtl: block.base_rtl,
        };
        Ok(ellipsis(shape(face, &piece, block.size)?))
    }

    /// Ends the last line with an ellipsis, unless it already ends the text.
    pub(super) fn add_ellipsis(&mut self, block: &mut Block) -> Result<(), RenderError> {
        let length = block.characters.len();
        let cut = |line: &&mut TextLine| line.runs.last().is_some_and(|run| run.end() != length);
        if !block.ellipsis || block.lines.last_mut().filter(cut).is_none() {
            return Ok(());
        }
        let dots = self.ellipsis_run(block)?;
        let max = block.max_width.unwrap_or(f32::MAX);
        let Some(line) = block.lines.last_mut() else {
            return Ok(());
        };
        line.runs
            .retain(|run| run.kind != RunKind::TrailingWhitespace);
        let total: f32 = line.runs.iter().map(|run| run.width).sum();
        remove(line, total + dots.width - max);
        line.runs.push(dots);
        block.height -= line.height;
        layout_line(line, block.base_rtl);
        block.height += line.height;
        Ok(())
    }
}
