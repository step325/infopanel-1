//! A secret to look for in the bytes of a sample, in every case it may be written in.

/// Each position of the secret, with the byte strings that may stand there.
pub(super) struct Pattern {
    units: Vec<Vec<Vec<u8>>>,
    /// Positions at the start and at the end that are matched but not masked.
    keep: (usize, usize),
}

impl Pattern {
    /// `bytes` as written, ignoring ASCII case.
    pub(super) fn bytes(bytes: &[u8]) -> Self {
        let cases = |b: &u8| {
            let mut cases = vec![vec![b.to_ascii_lowercase()], vec![b.to_ascii_uppercase()]];
            cases.dedup();
            cases
        };
        Self::new(bytes.iter().map(cases).collect())
    }

    /// `text` written with `encode`, ignoring the case of every letter. `None` if one of
    /// its characters cannot be written in any case.
    pub(super) fn text(text: &str, encode: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Self> {
        let unit = |c: char| {
            let mut forms: Vec<_> = cases(c).iter().filter_map(|t| encode(t)).collect();
            // The longest first, so that a whole form is preferred to its beginning.
            forms.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
            forms.dedup();
            (!forms.is_empty()).then_some(forms)
        };
        text.chars().map(unit).collect::<Option<_>>().map(Self::new)
    }

    fn new(units: Vec<Vec<Vec<u8>>>) -> Self {
        Self {
            units,
            keep: (0, 0),
        }
    }

    /// Leaves the first and last positions as they are: they only give the context.
    pub(super) fn keeping(mut self, keep: (usize, usize)) -> Self {
        self.keep = keep;
        self
    }

    /// Whether some positions are only context.
    pub(super) fn has_context(&self) -> bool {
        self.keep != (0, 0)
    }

    /// Bytes of the shortest text that matches.
    pub(super) fn shortest(&self) -> usize {
        let least = |unit: &Vec<Vec<u8>>| unit.iter().map(Vec::len).min().unwrap_or_default();
        self.units.iter().map(least).sum()
    }

    /// Overwrites with `x` every occurrence; no length changes.
    pub(super) fn mask(&self, bytes: &mut [u8]) {
        let mut at = 0;
        while at < bytes.len() {
            match self.matched(&bytes[at..]) {
                Some((from, to, len)) if len > 0 => {
                    bytes[at + from..at + to].fill(b'x');
                    at += len;
                }
                _ => at += 1,
            }
        }
    }

    /// Where the part to mask begins and ends, and the length of the whole match.
    fn matched(&self, bytes: &[u8]) -> Option<(usize, usize, usize)> {
        let (first, last) = self.keep;
        let (mut at, mut from, mut to) = (0, 0, 0);
        for (position, unit) in self.units.iter().enumerate() {
            if position == first {
                from = at;
            }
            let rest = &bytes[at..];
            at += unit.iter().find(|form| rest.starts_with(form))?.len();
            if position + last < self.units.len() {
                to = at;
            }
        }
        Some((from, to.max(from), at))
    }
}

/// The ways `c` may be written.
fn cases(c: char) -> Vec<String> {
    let upper: String = c.to_uppercase().collect();
    let mut cases = vec![
        c.to_string(),
        c.to_lowercase().collect(),
        upper.to_lowercase(),
        upper,
    ];
    // The Greek sigma has a second lower case, used at the end of a word.
    if matches!(c, 'Σ' | 'σ' | 'ς') {
        cases.extend(['Σ', 'σ', 'ς'].map(String::from));
    }
    cases
}
