//! The computer names and serial numbers written in the names of the sensor groups.

use super::Header;

/// Where the two names of a sensor group are, and their length. Only HWiNFO's own name
/// starts with the computer name; the custom one is whatever the user typed.
const DEFAULT_NAME: usize = 8;
const CUSTOM_NAME: usize = 136;
const NAME: usize = 128;
const SHORTEST_SERIAL: usize = 8;
/// Shorter texts in parentheses are masked only between their parentheses.
const SHORTEST_ALONE: usize = 3;
/// How the groups of a disk and of its S.M.A.R.T. data are called.
const DISK_GROUPS: [&[u8]; 2] = [b"drive:", b"s.m.a.r.t"];
/// Marks that are in parentheses in the names of disks and identify nothing.
const INNOCUOUS: [&[u8]; 4] = [b"r", b"tm", b"c", b"sm"];

/// A text to mask, with the bytes of context at its start and end.
pub(super) struct Secret {
    pub(super) bytes: Vec<u8>,
    pub(super) keep: (usize, usize),
}

/// What the group names hold.
#[derive(Default)]
pub(super) struct Named {
    pub(super) secrets: Vec<Secret>,
    /// Texts in parentheses that were not taken for serial numbers.
    pub(super) skipped: Vec<Vec<u8>>,
}

impl Named {
    /// Reads every group of `bytes`, which hold all `header` describes.
    pub(super) fn read(bytes: &[u8], header: &Header) -> Self {
        let mut named = Self::default();
        let groups = header.sensors;
        for group in 0..groups.count {
            let block = groups.offset + group * groups.stride;
            named.group([DEFAULT_NAME, CUSTOM_NAME].map(|at| {
                let field = &bytes[block + at..block + at + NAME];
                field.split(|&b| b == 0).next().unwrap_or_default()
            }));
        }
        named
    }

    fn group(&mut self, names: [&[u8]; 2]) {
        if let Some(computer) = computer_name(names[0]) {
            self.take(computer.to_vec(), (0, 0));
        }
        let disk = names.iter().any(|name| is_disk(name));
        for (inside, closed) in names.iter().flat_map(|name| parenthesised(name)) {
            let text = inside.trim_ascii();
            if text.is_empty() || INNOCUOUS.iter().any(|m| text.eq_ignore_ascii_case(m)) {
                continue;
            }
            if !disk && !is_serial(inside) {
                self.skipped.push(inside.to_vec());
            } else if inside.len() >= SHORTEST_ALONE {
                self.take(inside.to_vec(), (0, 0));
            } else {
                let close: &[u8] = if closed { b")" } else { b"" };
                let whole = [b"(", inside, close].concat();
                self.take(whole, (1, close.len()));
            }
        }
    }

    fn take(&mut self, bytes: Vec<u8>, keep: (usize, usize)) {
        self.secrets.push(Secret { bytes, keep });
    }
}

fn computer_name(text: &[u8]) -> Option<&[u8]> {
    let rest = text.strip_prefix(b"[")?;
    let end = rest.iter().position(|&b| b == b']')?;
    Some(&rest[..end])
}

fn is_disk(name: &[u8]) -> bool {
    DISK_GROUPS.iter().any(|mark| {
        name.windows(mark.len())
            .any(|w| w.eq_ignore_ascii_case(mark))
    })
}

/// Long, no spaces, with digits.
fn is_serial(text: &[u8]) -> bool {
    text.len() >= SHORTEST_SERIAL && !text.contains(&b' ') && text.iter().any(u8::is_ascii_digit)
}

/// What follows each `(`, up to the `)` that closes it or else to the end of the field,
/// and whether it is closed.
fn parenthesised(text: &[u8]) -> impl Iterator<Item = (&[u8], bool)> {
    let opened = text.iter().enumerate().filter(|&(_, &b)| b == b'(');
    opened.map(|(at, _)| {
        let rest = &text[at + 1..];
        let mut depth = 0_usize;
        for (end, &b) in rest.iter().enumerate() {
            match b {
                b'(' => depth += 1,
                b')' if depth == 0 => return (&rest[..end], true),
                b')' => depth -= 1,
                _ => {}
            }
        }
        (rest, false)
    })
}
