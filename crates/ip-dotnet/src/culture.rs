use std::borrow::Cow;

/// The parts of a .NET `NumberFormatInfo` that the application's formats depend on.
///
/// Negative numbers are always written as sign then digits (`NumberNegativePattern` 1).
/// The presets hold what .NET 8 reports with ICU and no user overrides; a locale read
/// from the system is built field by field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Culture {
    /// Between the integer and the decimal digits.
    pub decimal_separator: Cow<'static, str>,
    /// Between groups of integer digits, used by the `N` format only.
    pub group_separator: Cow<'static, str>,
    /// Group sizes from the right; the last one repeats, and 0 stops the grouping.
    pub group_sizes: Cow<'static, [u8]>,
    /// Written before negative numbers, negative zero included.
    pub negative_sign: Cow<'static, str>,
    /// Decimal digits of `F` and `N` when the format names none.
    pub decimal_digits: u32,
    /// Text for "not a number".
    pub nan: Cow<'static, str>,
    /// Text for positive infinity.
    pub positive_infinity: Cow<'static, str>,
    /// Text for negative infinity.
    pub negative_infinity: Cow<'static, str>,
}

impl Culture {
    /// `CultureInfo.InvariantCulture`.
    pub const INVARIANT: Self = Self {
        decimal_separator: Cow::Borrowed("."),
        group_separator: Cow::Borrowed(","),
        group_sizes: Cow::Borrowed(&[3]),
        negative_sign: Cow::Borrowed("-"),
        decimal_digits: 2,
        nan: Cow::Borrowed("NaN"),
        positive_infinity: Cow::Borrowed("Infinity"),
        negative_infinity: Cow::Borrowed("-Infinity"),
    };

    /// English, United States.
    pub const EN_US: Self = Self {
        decimal_digits: 3,
        positive_infinity: Cow::Borrowed("\u{221e}"),
        negative_infinity: Cow::Borrowed("-\u{221e}"),
        ..Self::INVARIANT
    };

    /// Italian, Italy.
    pub const IT_IT: Self = Self {
        decimal_separator: Cow::Borrowed(","),
        group_separator: Cow::Borrowed("."),
        ..Self::EN_US
    };

    /// German, Germany: the same number format as Italian.
    pub const DE_DE: Self = Self::IT_IT;

    /// French, France: groups are separated by a narrow no-break space.
    pub const FR_FR: Self = Self {
        group_separator: Cow::Borrowed("\u{202f}"),
        ..Self::IT_IT
    };
}
