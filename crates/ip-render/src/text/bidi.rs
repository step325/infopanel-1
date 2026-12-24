//! The directions of a text, as `TextBlock.BuildFontRuns` of RichTextKit reads them: the
//! whole text is one paragraph, newlines included, and its direction is that of the
//! first strong character.

use std::ops::Range;

use unicode_bidi::{BidiClass, ParagraphBidiInfo, bidi_class};

/// An empty isolate. Without one, `unicode-bidi` takes a text with no right to left
/// letter for left to right only, also when its Arabic numbers are not.
const SENTINEL: &str = "\u{2066}\u{2069}";

/// The resolved embedding level of every character.
pub(super) struct Directions {
    levels: Vec<u8>,
    /// The paragraph is right to left.
    pub(super) base_rtl: bool,
}

/// An embedding, override or isolate control.
fn is_control(class: BidiClass) -> bool {
    use BidiClass::*;
    matches!(class, LRE | RLE | LRO | RLO | PDF | LRI | RLI | FSI | PDI)
}

/// What rule L1 takes for white space.
fn is_blank(class: BidiClass) -> bool {
    use BidiClass::*;
    is_control(class) || matches!(class, BN | WS)
}

/// The level an embedding or override gives itself.
fn embedded(class: BidiClass, base: u8) -> Option<u8> {
    use BidiClass::*;
    match class {
        RLE | RLO => Some((base + 1) | 1),
        LRE | LRO => Some((base + 2) & !1),
        _ => None,
    }
}

/// With embeddings or isolates, a character rule X9 removes takes the level before it;
/// the first one has none before it and keeps its own.
fn after_the_one_before(classes: &[(BidiClass, u8)], base: u8) -> Vec<u8> {
    use BidiClass::*;
    let mut levels: Vec<u8> = Vec::with_capacity(classes.len());
    // Rule L1 ran before and may have put the first one back, when only blanks and
    // controls lead from it to a separator or to the end.
    let after = classes
        .iter()
        .find(|(class, _)| !is_blank(*class))
        .map(|&(class, _)| class);
    let ending = matches!(after, None | Some(BidiClass::S | BidiClass::B));
    for &(class, resolved) in classes {
        let level = match class {
            LRE | RLE | LRO | RLO | PDF | BN => levels
                .last()
                .copied()
                .or_else(|| embedded(class, base).filter(|_| !ending))
                .unwrap_or(base),
            _ => resolved,
        };
        levels.push(level);
    }
    levels
}

/// Without them RichTextKit removes nothing: a boundary neutral, and the marks on it,
/// are neither strong nor neutral, so rule I2 lifts them in a right to left paragraph.
/// Rule L1 still puts those that end a segment or the text back.
fn boundary_neutrals_along(classes: &[(BidiClass, u8)], base: u8) -> Vec<u8> {
    use BidiClass::*;
    let lifted = base + base % 2;
    let mut levels: Vec<u8> = classes.iter().map(|&(_, level)| level).collect();
    let mut neutral = false;
    for (level, &(class, _)) in levels.iter_mut().zip(classes) {
        neutral = class == BN || (neutral && class == NSM);
        if neutral {
            *level = lifted;
        }
    }
    let mut ending = true;
    for (level, &(class, _)) in levels.iter_mut().zip(classes).rev() {
        ending = matches!(class, S | B) || (ending && is_blank(class));
        if ending {
            *level = base;
        }
    }
    levels
}

impl Directions {
    /// Resolves the levels of `text`.
    pub(super) fn of(text: &str) -> Self {
        let padded = format!("{text}{SENTINEL}");
        let info = ParagraphBidiInfo::new(&padded, None);
        let resolved = info.reordered_levels(0..padded.len());
        let base = info.paragraph_level.number();
        let levels = text
            .char_indices()
            .map(|(at, c)| (bidi_class(c), resolved[at].number()));
        let classes: Vec<(BidiClass, u8)> = levels.collect();
        let levels = match text.chars().any(|c| is_control(bidi_class(c))) {
            true => after_the_one_before(&classes, base),
            false => boundary_neutrals_along(&classes, base),
        };
        Self {
            levels,
            base_rtl: base % 2 == 1,
        }
    }

    /// The stretches of one level, with whether they read right to left.
    pub(super) fn runs(&self) -> impl Iterator<Item = (Range<usize>, bool)> {
        let mut start = 0;
        let stretches = self.levels.chunk_by(|level, next| level == next);
        stretches.map(move |stretch| {
            let range = start..start + stretch.len();
            start = range.end;
            (range, stretch[0] % 2 == 1)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Directions;

    fn runs(text: &str) -> Vec<(usize, usize, bool)> {
        let directions = Directions::of(text);
        let runs = directions.runs();
        runs.map(|(range, rtl)| (range.start, range.end, rtl))
            .collect()
    }

    #[test]
    fn arabic_numbers_alone_still_turn_the_space_between_them_deduced() {
        let text = "\u{664} \u{665}";
        assert_eq!(runs(text), [(0, 1, false), (1, 2, true), (2, 3, false)]);
        assert!(!Directions::of(text).base_rtl);
    }

    #[test]
    fn a_zero_width_joiner_leaves_a_right_to_left_word_observed() {
        let inside = "\u{5d0}\u{200c}\u{5d1}";
        assert_eq!(runs(inside), [(0, 1, true), (1, 2, false), (2, 3, true)]);
        assert_eq!(runs("\u{5d0}\u{200c}"), [(0, 2, true)]);
    }

    #[test]
    fn the_first_strong_character_decides_for_every_line_deduced() {
        assert!(Directions::of("45 \u{5d0}\nabc").base_rtl);
        assert!(!Directions::of("abc\n\u{5d0}").base_rtl);
    }
}
