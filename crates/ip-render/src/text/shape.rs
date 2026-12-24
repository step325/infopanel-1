//! `TextShaper.Shape`: HarfBuzz at scale 512, then scaled to the size.

use std::rc::Rc;

use harfrust::{Buffer, ShapeOptions, ShaperFont};

use super::face::{Face, OVER_SCALE};
use super::run::{GlyphRun, RunKind};
use crate::RenderError;

/// The characters of one run.
pub(super) struct Piece<'a> {
    /// Its code points.
    pub(super) characters: &'a [u32],
    /// The index of the first one in the text.
    pub(super) start: usize,
    /// The advance to force, when this font stands in for a fixed pitch one.
    pub(super) pitch: Option<f32>,
}

fn harfbuzz(face: &Face, characters: &[u32]) -> Result<Buffer, RenderError> {
    let error = || RenderError::Shaping(face.typeface.family_name());
    let font = ShaperFont::new(&face.shaping).with_scale(OVER_SCALE);
    let mut buffer = Buffer::new();
    buffer.push_codepoints(characters);
    buffer.guess_segment_properties();
    harfrust::shape(&font, &mut buffer, ShapeOptions::new()).map_err(|_| error())?;
    Ok(buffer)
}

/// Keeps the columns of a fixed pitch font across the glyphs of its stand-in.
struct Columns {
    width: f32,
    cursor: f32,
}

impl Columns {
    /// Ends a cluster: moves `cursor` to the next column unless the glyph is wider.
    fn advance(&mut self, cursor: &mut f32, glyph_x: Option<&mut f32>) {
        self.cursor += self.width;
        if self.cursor > *cursor {
            if let Some(x) = glyph_x {
                *x += (self.cursor - *cursor) / 2.0;
            }
            *cursor = self.cursor;
        } else {
            self.cursor = *cursor;
        }
    }
}

/// Glyphs and positions of one run, with the pen starting at zero.
pub(super) fn shape(face: Rc<Face>, piece: &Piece<'_>, size: f32) -> Result<GlyphRun, RenderError> {
    let buffer = harfbuzz(&face, piece.characters)?;
    let (infos, positions) = (buffer.glyph_infos(), buffer.glyph_positions());
    let scale = size / OVER_SCALE as f32;
    let mut run = GlyphRun::new(face, piece.start, piece.characters.len(), size);
    let mut columns = piece.pitch.map(|width| Columns {
        width: width * scale,
        cursor: 0.0,
    });
    let mut cursor = (0.0_f32, 0.0_f32);
    for (index, (info, place)) in infos.iter().zip(positions).enumerate() {
        let cluster = info.cluster as usize;
        let first = index == 0 || infos[index - 1].cluster != info.cluster;
        if let Some(x) = run.xs.get_mut(cluster)
            && (first || cursor.0 < *x)
        {
            *x = cursor.0;
        }
        let mut x = cursor.0 + place.x_offset as f32 * scale;
        let y = cursor.1 - place.y_offset as f32 * scale;
        cursor.0 += place.x_advance as f32 * scale;
        cursor.1 += place.y_advance as f32 * scale;
        let last = infos
            .get(index + 1)
            .is_none_or(|next| next.cluster != info.cluster);
        if let Some(columns) = columns.as_mut().filter(|_| last) {
            columns.advance(&mut cursor.0, first.then_some(&mut x));
        }
        run.glyphs
            .push(u16::try_from(info.glyph_id).unwrap_or_default());
        run.positions.push((x, y));
        run.clusters.push(cluster + piece.start);
    }
    for index in 1..run.xs.len() {
        if run.xs[index] == 0.0 {
            run.xs[index] = run.xs[index - 1];
        }
    }
    run.width = cursor.0;
    Ok(run)
}

/// What the columns are when `face` stands in for `base`.
pub(super) fn pitch(face: &Face, base: &Face) -> Option<f32> {
    base.fixed_width.filter(|_| face.id() != base.id())
}

/// Marks the run as the ellipsis, which RichTextKit does after shaping it.
pub(super) fn ellipsis(mut run: GlyphRun) -> GlyphRun {
    run.kind = RunKind::Ellipsis;
    run
}
