//! `FontRun`: shaped glyphs of one font, which line breaking cuts.

use std::rc::Rc;

use super::face::Face;

/// What a run is in its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunKind {
    /// Text.
    Normal,
    /// The spaces a line ends with: not painted, not measured.
    TrailingWhitespace,
    /// The three dots of a cut line.
    Ellipsis,
}

/// Shaped glyphs of one font.
#[derive(Clone)]
pub struct GlyphRun {
    /// What the run is.
    pub kind: RunKind,
    /// Family of its font.
    pub family: String,
    /// Index of its first character in the text (0 for the ellipsis).
    pub start: usize,
    /// Number of characters.
    pub len: usize,
    /// Left edge in the text.
    pub x: f32,
    /// The run reads right to left.
    pub rtl: bool,
    /// Advance of the whole run.
    pub width: f32,
    /// Glyph identifiers.
    pub glyphs: Vec<u16>,
    /// Glyph origins: inside the run until the lines are placed, then in the text.
    pub positions: Vec<(f32, f32)>,
    /// The character of each glyph.
    pub(super) clusters: Vec<usize>,
    /// The pen position before each character, from the left of the run; right to left
    /// that is where the character ends, on its right.
    pub(super) xs: Vec<f32>,
    pub(super) face: Rc<Face>,
    pub(super) size: f32,
}

impl std::fmt::Debug for GlyphRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let span = (self.start, self.len);
        write!(f, "{:?} {} {span:?} at {}", self.kind, self.family, self.x)
    }
}

impl GlyphRun {
    pub(super) fn new(face: Rc<Face>, start: usize, len: usize, size: f32) -> Self {
        Self {
            kind: RunKind::Normal,
            family: face.typeface.family_name(),
            start,
            len,
            x: 0.0,
            rtl: false,
            width: 0.0,
            glyphs: Vec::new(),
            positions: Vec::new(),
            clusters: Vec::new(),
            xs: vec![0.0; len],
            face,
            size,
        }
    }

    pub(super) fn end(&self) -> usize {
        self.start + self.len
    }

    /// Ascent (negative), descent and leading at the size of the run.
    pub(super) fn vertical(&self) -> (f32, f32, f32) {
        let (ascent, descent, leading) = self.face.vertical;
        let scaled = |value: f32| value * self.size / super::face::OVER_SCALE as f32;
        (scaled(ascent), scaled(descent), scaled(leading))
    }

    /// The width of the text of the run before a character, from the side it starts on.
    pub(super) fn leading_width(&self, character: usize) -> f32 {
        if character == self.end() {
            return self.width;
        }
        // RichTextKit tests the index in the text here, not in the run.
        if character == 0 {
            return 0.0;
        }
        let inside = character.checked_sub(self.start);
        match inside.and_then(|at| self.xs.get(at)) {
            Some(&x) if self.rtl => self.width - x,
            Some(&x) => x,
            None => 0.0,
        }
    }

    /// The last character before which the run fits in `room`; with `force`, at least
    /// one glyph stays.
    pub(super) fn break_position(&self, room: f32, force: bool) -> usize {
        let (mut fitting, mut first_wide, mut before) = (self.start, None, 0.0);
        for character in self.start..self.end() {
            let width = self.leading_width(character);
            if before != width {
                first_wide.get_or_insert(character);
                if width < room {
                    fitting = character;
                } else {
                    break;
                }
            }
            before = width;
        }
        if fitting > self.start || !force {
            return fitting;
        }
        match first_wide {
            Some(character) if character > self.start => character,
            _ => self.end(),
        }
    }

    /// The first glyph of the part on the right when the run is cut before `character`.
    fn glyph_cut(&self, character: usize) -> usize {
        let mut clusters = self.clusters.iter();
        match self.rtl {
            true => clusters
                .rposition(|&c| c >= character)
                .map_or(0, |at| at + 1),
            false => clusters
                .position(|&c| c >= character)
                .unwrap_or(self.clusters.len()),
        }
    }

    /// Moves the pen positions and the glyphs to the left.
    fn shift(&mut self, by: f32) {
        self.xs.iter_mut().for_each(|x| *x -= by);
        self.positions.iter_mut().for_each(|place| place.0 -= by);
    }

    /// Cuts the run before `character`, which lies inside it, and returns the rest.
    pub(super) fn split_off(&mut self, character: usize) -> Self {
        let at = character - self.start;
        let glyph = self.glyph_cut(character);
        let left = self.xs.get(at).copied().unwrap_or(self.width);
        let right = self.width - left;
        let mut rest = Self {
            start: character,
            len: self.len - at,
            glyphs: self.glyphs.split_off(glyph),
            positions: self.positions.split_off(glyph),
            clusters: self.clusters.split_off(glyph),
            xs: self.xs.split_off(at),
            family: self.family.clone(),
            face: self.face.clone(),
            ..*self
        };
        self.len = at;
        if self.rtl {
            // The characters that come later are drawn on the left.
            std::mem::swap(&mut self.glyphs, &mut rest.glyphs);
            std::mem::swap(&mut self.positions, &mut rest.positions);
            std::mem::swap(&mut self.clusters, &mut rest.clusters);
            self.shift(left);
            (rest.width, self.width) = (left, right);
        } else {
            rest.shift(left);
            (self.width, rest.width) = (left, right);
        }
        rest
    }
}
