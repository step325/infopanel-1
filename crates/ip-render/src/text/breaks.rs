//! `LineBreaker` of Topten.RichTextKit 0.4.167 (Apache-2.0): where a text may break.
//! The classes of the characters come from `unicode-linebreak`, the rules are those of
//! the original pair table, which is older than the current UAX #14.

use super::classes::{BA, BK, CR, HL, HY, LF, NL, RI, SP, WJ, ZWJ, class};
use super::pair_table::PAIRS;

/// A place where a line may end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Break {
    /// The line is measured up to here.
    pub(super) measure: usize,
    /// The next line starts here.
    pub(super) wrap: usize,
    /// The line must end here.
    pub(super) required: bool,
}

/// `findPriorNonWhitespace`.
fn measure_before(classes: &[u8], mut from: usize) -> usize {
    if from > 0 && matches!(classes[from - 1], BK | LF | CR) {
        from -= 1;
    }
    while from > 0 && classes[from - 1] == SP {
        from -= 1;
    }
    from
}

/// `mapFirst`.
fn first(class: u8) -> u8 {
    match class {
        LF | NL => BK,
        SP => WJ,
        other => other,
    }
}

struct State {
    current: u8,
    next: u8,
    after_joiner: bool,
    after_hebrew: bool,
    indicators: u8,
}

impl State {
    /// `getSimpleBreak`: the classes the pair table does not hold.
    fn simple(&mut self) -> bool {
        match self.next {
            SP => true,
            BK | LF | NL => {
                self.current = BK;
                true
            }
            CR => {
                self.current = CR;
                true
            }
            _ => false,
        }
    }

    /// `getPairTableBreak`.
    fn pair(&mut self, last: u8) -> bool {
        let row = PAIRS.get(usize::from(self.current));
        let cell = row.and_then(|row| row.get(usize::from(self.next)));
        let mut breaks = match cell.copied() {
            Some(b'0') => true,
            Some(b'1') => last == SP,
            Some(b'2') if last != SP => return false,
            Some(b'2') => true,
            Some(b'3') if last != SP => return false,
            _ => false,
        };
        if self.after_joiner {
            breaks = false;
        }
        // LB21a
        if self.after_hebrew && (self.current == HY || self.current == BA) {
            breaks = false;
            self.after_hebrew = false;
        } else {
            self.after_hebrew = self.current == HL;
        }
        // LB30a
        if self.current == RI {
            self.indicators += 1;
            if self.indicators == 2 && self.next == RI {
                breaks = true;
                self.indicators = 0;
            }
        } else {
            self.indicators = 0;
        }
        self.current = self.next;
        breaks
    }
}

/// Every place where the text may break.
pub(super) fn opportunities(text: &[u32]) -> Vec<Break> {
    let classes: Vec<u8> = text.iter().map(|&c| class(c)).collect();
    let Some(&start) = classes.first() else {
        return Vec::new();
    };
    let mut state = State {
        current: first(start),
        next: start,
        after_joiner: start == ZWJ,
        after_hebrew: false,
        indicators: 0,
    };
    let (mut breaks, mut last_position) = (Vec::new(), 0);
    let mut found = |at: usize, required| {
        breaks.push(Break {
            measure: measure_before(&classes, at),
            wrap: at,
            required,
        });
    };
    for (at, &next) in classes.iter().enumerate().skip(1) {
        last_position = at;
        let last = state.next;
        state.next = next;
        let newline = state.current == BK || (state.current == CR && next != LF);
        if newline {
            state.current = first(next);
            found(at, true);
            continue;
        }
        let breaks_here = !state.simple() && state.pair(last);
        state.after_joiner = state.next == ZWJ;
        if breaks_here {
            found(at, false);
        }
    }
    if last_position < classes.len() {
        let required = state.current == BK || (state.current == CR && state.next != LF);
        found(classes.len(), required);
    }
    breaks
}

/// The newlines only, for a text without a width.
pub(super) fn mandatory(text: &[u32]) -> Vec<Break> {
    let classes: Vec<u8> = text.iter().map(|&c| class(c)).collect();
    let newlines = classes.iter().enumerate().filter_map(|(at, &class)| {
        let length = match class {
            CR if classes.get(at + 1) == Some(&LF) => 2,
            BK | CR | LF => 1,
            _ => return None,
        };
        Some(Break {
            measure: at,
            wrap: at + length,
            required: true,
        })
    });
    newlines.collect()
}
