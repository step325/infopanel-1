//! `TextBlock.Layout`: the text shaped into runs.

use skia_safe::Typeface;
use skia_safe::font_style::Slant;

use super::bidi::Directions;
use super::run::{GlyphRun, RunKind};
use super::shape::{Piece, pitch, shape};
use super::{FontLibrary, TextLayout, TextLine, TextRequest};
use crate::RenderError;

/// The state of one layout.
pub(super) struct Block {
    pub(super) characters: Vec<u32>,
    /// What the font mapper of RichTextKit finds for the style of the chosen font.
    pub(super) mapped: Typeface,
    pub(super) size: f32,
    pub(super) max_width: Option<f32>,
    pub(super) one_line: bool,
    pub(super) ellipsis: bool,
    /// The paragraph is right to left.
    pub(super) base_rtl: bool,
    /// The runs that are not in a line yet.
    pub(super) runs: Vec<GlyphRun>,
    pub(super) lines: Vec<TextLine>,
    pub(super) height: f32,
}

/// Characters of one font and direction, shaped together so that they kern, then cut
/// apart where the stretches they come from meet.
struct Unshaped {
    typeface: Typeface,
    rtl: bool,
    start: usize,
    end: usize,
    cuts: Vec<usize>,
}

impl FontLibrary {
    /// RichTextKit is given family, weight, width and slant of the chosen font, not the
    /// font itself, and looks it up again.
    fn mapped(&mut self, chosen: &Typeface) -> Typeface {
        let style = chosen.font_style();
        let slant = match style.slant() {
            Slant::Upright => Slant::Upright,
            _ => Slant::Italic,
        };
        let style = skia_safe::FontStyle::new(style.weight(), style.width(), slant);
        let family = chosen.family_name();
        let found = self.mgr.legacy_make_typeface(Some(family.as_str()), style);
        found.unwrap_or_else(|| chosen.clone())
    }

    /// The stretches of one direction, each split among the fonts that have its
    /// characters.
    fn unshaped(&mut self, text: &str, base: &Typeface) -> (Vec<Unshaped>, bool) {
        let directions = Directions::of(text);
        let bytes: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
        let byte = |character: usize| bytes.get(character).copied().unwrap_or(text.len());
        let mut groups: Vec<Unshaped> = Vec::new();
        for (range, rtl) in directions.runs() {
            let stretch = &text[byte(range.start)..byte(range.end)];
            for span in self.spans(stretch, base) {
                let (start, end) = (range.start + span.start, range.start + span.end);
                let font = span.typeface.unique_id();
                match groups.last_mut() {
                    Some(last) if last.rtl == rtl && last.typeface.unique_id() == font => {
                        last.cuts.push(start);
                        last.end = end;
                    }
                    _ => groups.push(Unshaped {
                        typeface: span.typeface,
                        rtl,
                        start,
                        end,
                        cuts: Vec::new(),
                    }),
                }
            }
        }
        (groups, directions.base_rtl)
    }

    /// Shapes the characters `start..end` of the text of a block.
    fn shape_span(
        &mut self,
        characters: &[u32],
        span: std::ops::Range<usize>,
        (typeface, rtl): (&Typeface, bool),
        base: &Typeface,
        size: f32,
    ) -> Result<GlyphRun, RenderError> {
        let (face, base) = (self.face(typeface)?, self.face(base)?);
        let piece = Piece {
            characters: &characters[span.clone()],
            start: span.start,
            pitch: pitch(&face, &base),
            rtl,
        };
        shape(face, &piece, size)
    }

    fn block(
        &mut self,
        text: &str,
        request: &TextRequest<'_>,
        font_scale: f32,
    ) -> Result<Block, RenderError> {
        let chosen = self.typeface(&request.font)?;
        let mapped = self.mapped(&chosen);
        let characters: Vec<u32> = text.chars().map(u32::from).collect();
        let size = request.size as f32 * font_scale;
        let mut runs = Vec::new();
        let (groups, base_rtl) = self.unshaped(text, &mapped);
        for group in groups {
            let span = group.start..group.end;
            let font = (&group.typeface, group.rtl);
            let mut run = self.shape_span(&characters, span, font, &mapped, size)?;
            for cut in group.cuts {
                let rest = run.split_off(cut);
                runs.push(std::mem::replace(&mut run, rest));
            }
            runs.push(run);
        }
        Ok(Block {
            characters,
            mapped,
            size,
            max_width: (request.width > 0).then_some(request.width as f32),
            one_line: request.wrap,
            ellipsis: request.ellipsis,
            base_rtl,
            runs,
            lines: Vec::new(),
            height: 0.0,
        })
    }

    /// Ends a line with the first `end` runs; those from `split` on are its trailing
    /// spaces. Such a run which reads against the paragraph is shaped again along it,
    /// and is then, as in RichTextKit, text like any other.
    pub(super) fn build_line(
        &mut self,
        block: &mut Block,
        split: usize,
        end: usize,
    ) -> Result<(), RenderError> {
        let end = end.min(block.runs.len());
        let mut runs: Vec<GlyphRun> = block.runs.drain(..end).collect();
        for run in runs.iter_mut().skip(split) {
            run.kind = RunKind::TrailingWhitespace;
            if run.rtl != block.base_rtl {
                let (span, typeface) = (run.start..run.end(), run.face.typeface.clone());
                let font = (&typeface, block.base_rtl);
                *run = self.shape_span(&block.characters, span, font, &block.mapped, block.size)?;
            }
        }
        block.add_line(runs);
        Ok(())
    }

    /// Lays a text out as RichTextKit does for `DrawString`.
    pub fn layout(
        &mut self,
        text: &str,
        request: &TextRequest<'_>,
        font_scale: f32,
    ) -> Result<TextLayout, RenderError> {
        if text.is_empty() {
            return Ok(TextLayout::default());
        }
        // RichTextKit drops the carriage return of every CR LF as it takes the text.
        let text = text.replace("\r\n", "\n");
        let mut block = self.block(&text, request, font_scale)?;
        self.break_lines(&mut block)?;
        Ok(block.finish(request))
    }
}
