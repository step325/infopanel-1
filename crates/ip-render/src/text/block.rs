//! `TextBlock.Layout`: the text shaped into runs.

use skia_safe::Typeface;
use skia_safe::font_style::Slant;

use super::run::GlyphRun;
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
    /// The runs that are not in a line yet.
    pub(super) runs: Vec<GlyphRun>,
    pub(super) lines: Vec<TextLine>,
    pub(super) height: f32,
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

    fn block(
        &mut self,
        text: &str,
        request: &TextRequest<'_>,
        font_scale: f32,
    ) -> Result<Block, RenderError> {
        let chosen = self.typeface(&request.font)?;
        let mapped = self.mapped(&chosen);
        let base = self.face(&mapped)?;
        let characters: Vec<u32> = text.chars().map(u32::from).collect();
        let size = request.size as f32 * font_scale;
        let mut runs = Vec::new();
        for span in self.spans(text, &mapped) {
            let face = self.face(&span.typeface)?;
            let piece = Piece {
                characters: &characters[span.start..span.end],
                start: span.start,
                pitch: pitch(&face, &base),
            };
            runs.push(shape(face, &piece, size)?);
        }
        Ok(Block {
            characters,
            mapped,
            size,
            max_width: (request.width > 0).then_some(request.width as f32),
            one_line: request.wrap,
            ellipsis: request.ellipsis,
            runs,
            lines: Vec::new(),
            height: 0.0,
        })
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
