//! `TextShaper.Shape`: HarfBuzz at scale 512, then scaled to the size.

use std::rc::Rc;

use harfrust::{Buffer, Direction, ShapeOptions, ShaperFont};

use super::face::{Face, OVER_SCALE};
use super::run::{GlyphRun, RunKind};
use super::spaces::missing_space_correction;
use crate::RenderError;

/// The characters of one run.
pub(super) struct Piece<'a> {
    /// Its code points.
    pub(super) characters: &'a [u32],
    /// The index of the first one in the text.
    pub(super) start: usize,
    /// The advance to force, when this font stands in for a fixed pitch one.
    pub(super) pitch: Option<f32>,
    /// Right to left.
    pub(super) rtl: bool,
}

fn harfbuzz(face: &Face, piece: &Piece<'_>) -> Result<Buffer, RenderError> {
    let error = || RenderError::Shaping(face.typeface.family_name());
    let font = ShaperFont::new(&face.shaping).with_scale(OVER_SCALE);
    let mut buffer = Buffer::new();
    buffer.push_codepoints(piece.characters);
    buffer.set_direction(match piece.rtl {
        true => Direction::RightToLeft,
        false => Direction::LeftToRight,
    });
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

/// The advance of a glyph at [`OVER_SCALE`]: that of the shaper, corrected for the space
/// it puts in the place of one the font lacks. The marks on such a space are left alone.
fn advance(face: &Face, character: u32, glyph: u32, shaped: i32) -> i32 {
    let glyph_of = |c: i32| face.typeface.unichar_to_glyph(c);
    let units_per_em = face.typeface.units_per_em().unwrap_or(OVER_SCALE);
    let correction = missing_space_correction(character, units_per_em);
    let substituted = correction != 0
        && glyph_of(character as i32) == 0
        && glyph == u32::from(glyph_of(' ' as i32));
    shaped + if substituted { correction } else { 0 }
}

/// The pen position before each character: left to right it is where its cluster starts,
/// right to left where it ends.
fn cluster_edge(xs: &mut [f32], cluster: usize, at: f32, first: bool, rtl: bool) {
    let Some(x) = xs.get_mut(cluster) else {
        return;
    };
    let further = if rtl { at > *x } else { at < *x };
    if first || further {
        *x = at;
    }
}

/// Gives the characters inside a cluster the position of the one before them in the
/// run, or after them when it reads right to left.
fn fill_edges(xs: &mut [f32], rtl: bool, width: f32) {
    if !rtl {
        for index in 1..xs.len() {
            if xs[index] == 0.0 {
                xs[index] = xs[index - 1];
            }
        }
        return;
    }
    if let Some(first) = xs.first_mut() {
        *first = width;
    }
    for index in (0..xs.len().saturating_sub(1)).rev() {
        if xs[index] == 0.0 {
            xs[index] = xs[index + 1];
        }
    }
}

/// Glyphs and positions of one run, with the pen starting at zero.
pub(super) fn shape(face: Rc<Face>, piece: &Piece<'_>, size: f32) -> Result<GlyphRun, RenderError> {
    let buffer = harfbuzz(&face, piece)?;
    let (infos, positions) = (buffer.glyph_infos(), buffer.glyph_positions());
    let scale = size / OVER_SCALE as f32;
    let mut run = GlyphRun::new(face, piece.start, piece.characters.len(), size);
    run.rtl = piece.rtl;
    let mut columns = piece.pitch.map(|width| Columns {
        width: width * scale,
        cursor: 0.0,
    });
    let mut cursor = (0.0_f32, 0.0_f32);
    for (index, (info, place)) in infos.iter().zip(positions).enumerate() {
        let cluster = info.cluster as usize;
        let first = index == 0 || infos[index - 1].cluster != info.cluster;
        if !piece.rtl {
            cluster_edge(&mut run.xs, cluster, cursor.0, first, false);
        }
        let mut x = cursor.0 + place.x_offset as f32 * scale;
        let y = cursor.1 - place.y_offset as f32 * scale;
        let character = piece.characters.get(cluster).copied();
        let character = character.unwrap_or_default();
        let advance = advance(&run.face, character, info.glyph_id, place.x_advance);
        cursor.0 += advance as f32 * scale;
        cursor.1 += place.y_advance as f32 * scale;
        let last = infos
            .get(index + 1)
            .is_none_or(|next| next.cluster != info.cluster);
        if let Some(columns) = columns.as_mut().filter(|_| last) {
            columns.advance(&mut cursor.0, first.then_some(&mut x));
        }
        if piece.rtl {
            cluster_edge(&mut run.xs, cluster, cursor.0, first, true);
        }
        run.glyphs
            .push(u16::try_from(info.glyph_id).unwrap_or_default());
        run.positions.push((x, y));
        run.clusters.push(cluster + piece.start);
    }
    fill_edges(&mut run.xs, piece.rtl, cursor.0);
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
