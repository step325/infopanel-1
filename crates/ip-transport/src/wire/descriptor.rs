//! HID report descriptors (HID 1.11 §6.2.2): how long the reports are and
//! whether they are numbered.

use std::collections::HashMap;

use crate::ReportLengths;

const LONG_ITEM: u8 = 0xfe;

/// What a descriptor says of the reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReportLayout {
    /// Longest report of each type, without the number byte.
    pub lengths: ReportLengths,
    /// Whether the reports carry a number.
    pub numbered: bool,
}

/// The global items in force.
#[derive(Debug, Clone, Copy, Default)]
struct Globals {
    size: u64,
    count: u64,
    id: u64,
}

#[derive(Default)]
struct Parser {
    globals: Globals,
    pushed: Vec<Globals>,
    numbered: bool,
    /// Bits of each report, by main item and number.
    bits: HashMap<(u8, u64), u64>,
}

impl Parser {
    fn item(&mut self, tag: u8, value: u64) {
        match tag {
            0x74 => self.globals.size = value,
            0x94 => self.globals.count = value,
            0x84 => {
                self.globals.id = value;
                self.numbered = true;
            }
            0xa4 => self.pushed.push(self.globals),
            0xb4 => self.globals = self.pushed.pop().unwrap_or(self.globals),
            0x80 | 0x90 | 0xb0 => {
                let more = self.globals.size.saturating_mul(self.globals.count);
                let bits = self.bits.entry((tag, self.globals.id)).or_default();
                *bits = bits.saturating_add(more);
            }
            _ => {}
        }
    }

    fn longest(&self, tag: u8) -> usize {
        let of_type = self.bits.iter().filter(|((t, _), _)| *t == tag);
        let longest = of_type.map(|(_, bits)| bits.div_ceil(8)).max();
        longest
            .and_then(|bytes| usize::try_from(bytes).ok())
            .unwrap_or(0)
    }
}

/// Reads a descriptor up to its end or to the first item cut short.
#[must_use]
pub fn report_layout(descriptor: &[u8]) -> ReportLayout {
    let mut parser = Parser::default();
    let mut rest = descriptor;
    while let [prefix, after @ ..] = rest {
        let size = match *prefix {
            LONG_ITEM => after.first().map_or(usize::MAX, |&n| usize::from(n) + 2),
            short => [0, 1, 2, 4][usize::from(short & 3)],
        };
        let Some(data) = after.get(..size) else {
            break;
        };
        if *prefix != LONG_ITEM {
            let value = data.iter().rev().fold(0, |v, &b| v << 8 | u64::from(b));
            parser.item(prefix & 0xfc, value);
        }
        rest = &after[size..];
    }
    ReportLayout {
        lengths: ReportLengths {
            input: parser.longest(0x80),
            output: parser.longest(0x90),
            feature: parser.longest(0xb0),
        },
        numbered: parser.numbered,
    }
}
