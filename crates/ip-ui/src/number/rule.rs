//! The limits and the steps of a field, and what a typed text is worth.

/// The limits of a field, those of the `.xaml` of the original.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rule {
    min: f64,
    max: f64,
    pub(super) step: f64,
    /// What PageUp and PageDown add: `LargeChange`, 10 unless the `.xaml` says.
    pub(super) large: f64,
    decimals: usize,
    /// A typed number below this is refused, as the setters of the original do, instead
    /// of being brought inside the limits.
    least: f64,
    /// The model follows the typing, not only the leaving.
    pub(super) live: bool,
    /// An empty box is a value, `NaN`: a `double?` of the original.
    optional: bool,
}

impl Rule {
    /// Whole numbers between the limits, stepped by one.
    pub(crate) const fn whole(min: i32, max: i32) -> Self {
        Self::new(min as f64, max as f64)
    }

    /// Numbers between the limits, without decimals until [`Rule::decimals`] says.
    pub(crate) const fn new(min: f64, max: f64) -> Self {
        Self {
            min,
            max,
            step: 1.0,
            large: 10.0,
            decimals: 0,
            least: f64::MIN,
            live: false,
            optional: false,
        }
    }

    /// A size: zero or less is refused (`Models/Profile.cs`, `TextDisplayItem.cs`).
    pub(crate) const fn size(largest: i32) -> Self {
        let mut rule = Self::whole(1, largest);
        rule.least = 1.0;
        rule
    }

    /// What Up and Down add.
    pub(crate) const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What PageUp and PageDown add.
    pub(crate) const fn large(mut self, large: f64) -> Self {
        self.large = large;
        self
    }

    /// The decimals the field takes and shows at most.
    pub(crate) const fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// For the fields with a `TextChanged` handler in the original.
    pub(crate) const fn while_typing(mut self) -> Self {
        self.live = true;
        self
    }

    /// For a `double?`: emptied, the box stands for no number, written as `NaN`.
    pub(crate) const fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// The value with the decimals it needs, up to those of the field.
    pub(super) fn shown(&self, value: f64) -> String {
        if value.is_nan() {
            return String::new();
        }
        let mut text = format!("{value:.*}", self.decimals);
        if text.contains('.') {
            let kept = text.trim_end_matches('0').trim_end_matches('.').len();
            text.truncate(kept);
        }
        if text == "-0" { "0".to_owned() } else { text }
    }

    fn rounded(&self, value: f64) -> f64 {
        self.shown(value).parse().unwrap_or(value)
    }

    /// The value a typed text stands for; `None` if the model has to keep its own.
    pub(super) fn accept(&self, text: &str) -> Option<f64> {
        if self.optional && text.trim().is_empty() {
            return Some(f64::NAN);
        }
        let mut number = typed_number(text)?;
        if self.decimals == 0 {
            // The handlers cast with `(int)`; `NumberBox` itself uses `Math.Round`.
            number = if self.live {
                number.trunc()
            } else {
                number.round_ties_even()
            };
        }
        let number = self.rounded(number);
        (number >= self.least).then(|| number.clamp(self.min, self.max))
    }

    pub(super) fn stepped(&self, from: f64, delta: f64) -> f64 {
        let from = if from.is_nan() { 0.0 } else { from };
        self.rounded(from + delta).clamp(self.min, self.max)
    }
}

/// A typed number, with a comma or a point before the decimals: the original reads it in
/// the language of the system.
fn typed_number(text: &str) -> Option<f64> {
    let plain = text.trim().replace(',', ".").replace('\u{2212}', "-");
    plain
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}
