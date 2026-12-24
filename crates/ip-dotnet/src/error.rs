use thiserror::Error;

/// A text that `XmlSerializer` would refuse to read as the requested type.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("not a valid XML {kind}: {text:?}")]
pub struct XmlValueError {
    /// The .NET type that was being read, such as `double` or `Guid`.
    pub kind: &'static str,
    /// The rejected text, as received.
    pub text: String,
}

impl XmlValueError {
    pub(crate) fn new(kind: &'static str, text: &str) -> Self {
        Self {
            kind,
            text: text.to_owned(),
        }
    }
}

/// A numeric format string outside the set this crate reproduces.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FormatError {
    /// Neither `F`, `N` nor a pattern made of `0`, `#` and one decimal point.
    #[error("unsupported numeric format: {0:?}")]
    Unsupported(String),
}

/// A date format that .NET refuses with a `FormatException`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DateFormatError {
    /// A single character that names no standard pattern.
    #[error("unknown standard date format: {0:?}")]
    UnknownStandard(char),
    /// A quoted text without its closing quote.
    #[error("unterminated quote in a date format")]
    UnterminatedQuote,
    /// A backslash with nothing after it.
    #[error("date format ends with a backslash")]
    TrailingBackslash,
    /// `%` at the end of the format or before another `%`.
    #[error("misplaced percent sign in a date format")]
    MisplacedPercent,
    /// More than seven `f` or `F`.
    #[error("more than seven decimals of a second in a date format")]
    FractionTooLong,
}
