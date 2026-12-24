//! `FontFallback.GetFontRuns`: the characters a font lacks come from another one.

use skia_safe::Typeface;
use unicode_segmentation::UnicodeSegmentation;

use super::FontLibrary;
use super::spaces::is_fallback_space;

/// A stretch of characters drawn with one font.
pub(super) struct Span {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) typeface: Typeface,
}

/// For each character, whether a grapheme starts there.
fn boundaries(text: &str) -> Vec<bool> {
    let mut starts = text.grapheme_indices(true).map(|(at, _)| at).peekable();
    text.char_indices()
        .map(|(at, _)| starts.next_if_eq(&at).is_some())
        .collect()
}

fn push(spans: &mut Vec<Span>, start: usize, end: usize, typeface: Typeface) {
    if start >= end {
        return;
    }
    spans.push(Span {
        start,
        end,
        typeface,
    });
}

impl FontLibrary {
    /// The system font for a character `base` lacks. Newlines and other controls get
    /// none, by choice: the oracle can find one for them, which then counts in the
    /// height of the line, but which one depends on the machine (on Linux the bitmap
    /// `Misc Fixed`) and what Windows does is not known. A font that cannot be shaped,
    /// such as the bitmap fonts of X11, is not taken either.
    fn match_character(&mut self, base: &Typeface, character: u32) -> Option<Typeface> {
        if char::from_u32(character).is_none_or(char::is_control) {
            return None;
        }
        let key = (base.unique_id(), character);
        if let Some(found) = self.matched.get(&key) {
            return found.clone();
        }
        let (family, style) = (base.family_name(), base.font_style());
        let character = character as i32;
        let found = self
            .mgr
            .match_family_style_character(family, style, &[], character);
        let found = found.filter(|other| self.face(other).is_ok());
        self.matched.insert(key, found.clone());
        found
    }

    /// The fonts of `text`, whose first choice is `base`.
    pub(super) fn spans(&mut self, text: &str, base: &Typeface) -> Vec<Span> {
        let characters: Vec<i32> = text.chars().map(|c| c as i32).collect();
        let starts = boundaries(text);
        let mut glyphs = vec![0; characters.len()];
        base.unichars_to_glyphs(&characters, &mut glyphs);
        let (mut spans, mut done, mut at) = (Vec::new(), 0, 0);
        while at < characters.len() {
            // A space the font lacks stays with it: the shaper gives it a width.
            let missing = glyphs[at] == 0
                && !is_fallback_space(characters[at] as u32)
                && starts[at]
                && self.match_character(base, characters[at] as u32).is_some();
            if !missing {
                at += 1;
                continue;
            }
            push(&mut spans, done, at, base.clone());
            let mut end = at + 1;
            while end < characters.len() && (glyphs[end] == 0 || !starts[end]) {
                end += 1;
            }
            done = self.matched_spans(&characters, &mut glyphs, (at, end), base, &mut spans);
            at = done.max(at + 1);
        }
        push(&mut spans, done, characters.len(), base.clone());
        spans
    }

    /// Splits `range`, which `base` lacks, among the fonts that have it. Returns where
    /// it stopped: before the end when no font has a character.
    fn matched_spans(
        &mut self,
        characters: &[i32],
        glyphs: &mut [u16],
        range: (usize, usize),
        base: &Typeface,
        spans: &mut Vec<Span>,
    ) -> usize {
        let (mut start, end) = range;
        while start < end {
            let Some(other) = self.match_character(base, characters[start] as u32) else {
                glyphs[start..end].fill(0);
                return start;
            };
            other.unichars_to_glyphs(&characters[start..end], &mut glyphs[start..end]);
            let mut next = start + 1;
            while next < end && glyphs[next] != 0 {
                next += 1;
            }
            push(spans, start, next, other);
            start = next;
        }
        end
    }
}
