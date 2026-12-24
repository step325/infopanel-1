//! The language of the user, which the caller reads from the system.

use std::borrow::Cow;

use ip_dotnet::{Culture, DateTimeCulture};

/// The parts of `CultureInfo.CurrentCulture` that the texts depend on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    /// Name such as `it-IT`, which upper and lower case depend on.
    pub name: Cow<'static, str>,
    /// How numbers are written.
    pub numbers: Culture,
    /// How dates are written.
    pub dates: DateTimeCulture,
}

impl Locale {
    /// `CultureInfo.InvariantCulture`.
    pub const INVARIANT: Self = Self {
        name: Cow::Borrowed(""),
        numbers: Culture::INVARIANT,
        dates: DateTimeCulture::INVARIANT,
    };

    /// English, United States.
    pub const EN_US: Self = Self {
        name: Cow::Borrowed("en-US"),
        numbers: Culture::EN_US,
        dates: DateTimeCulture::EN_US,
    };

    /// Italian, Italy.
    pub const IT_IT: Self = Self {
        name: Cow::Borrowed("it-IT"),
        numbers: Culture::IT_IT,
        dates: DateTimeCulture::IT_IT,
    };
}
