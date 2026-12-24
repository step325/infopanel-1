//! A version as `System.Version` reads and writes it.

use std::fmt;

/// Two to four numbers separated by dots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    parts: [i32; 4],
    written: usize,
}

impl Version {
    pub(super) const fn new(parts: [i32; 4], written: usize) -> Self {
        Self { parts, written }
    }

    /// `Version.TryParse`: each number may have blanks around it and a sign, and must not
    /// be negative.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = [0; 4];
        let mut written = 0;
        for piece in text.split('.') {
            let number = piece.trim_matches(|c| matches!(c, ' ' | '\t'..='\r'));
            let number: i32 = number.parse().ok().filter(|n| *n >= 0)?;
            *parts.get_mut(written)? = number;
            written += 1;
        }
        (written >= 2).then_some(Self { parts, written })
    }

    /// Compares the numbers, a missing one counting as 0. `System.Version` counts it as
    /// -1, so its `2.0` would be older than `2.0.0.0`.
    pub fn is_older_than(&self, other: &Self) -> bool {
        self.parts < other.parts
    }
}

/// As many numbers as were written.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, part) in self.parts.iter().take(self.written).enumerate() {
            if at > 0 {
                f.write_str(".")?;
            }
            write!(f, "{part}")?;
        }
        Ok(())
    }
}
