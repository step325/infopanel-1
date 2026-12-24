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
