use std::fmt;
use std::str::FromStr;

use crate::XmlValueError;

/// Hyphen positions in the `D` form.
const HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// A .NET `Guid`, holding its bytes in the order the text shows them.
///
/// `Display` writes the form .NET writes: lower case with hyphens, no braces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Guid([u8; 16]);

impl Guid {
    /// Builds a `Guid` from bytes in text order (not `Guid.ToByteArray` order).
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// The bytes in text order.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

impl FromStr for Guid {
    type Err = XmlValueError;

    /// Accepts 32 digits, the hyphenated form, and the latter inside `{}` or `()`, in
    /// either case and with any surrounding white space. The rare `{0x...}` form that
    /// .NET also reads is refused.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse(text.trim()).ok_or_else(|| XmlValueError::new("Guid", text))
    }
}

fn parse(text: &str) -> Option<Guid> {
    let wrapped = [('{', '}'), ('(', ')')]
        .iter()
        .find_map(|&(open, close)| text.strip_prefix(open)?.strip_suffix(close));
    let body = wrapped.unwrap_or(text);
    let hyphenated = body.len() == 36 && HYPHENS.iter().all(|&i| body.as_bytes()[i] == b'-');
    let plain = body.len() == 32 && wrapped.is_none();
    if !hyphenated && !plain {
        return None;
    }
    let digits: Vec<u8> = body
        .bytes()
        .enumerate()
        .filter(|(i, _)| !(hyphenated && HYPHENS.contains(i)))
        .map(|(_, b)| {
            char::from(b)
                .to_digit(16)
                .and_then(|d| u8::try_from(d).ok())
        })
        .collect::<Option<_>>()?;
    let mut bytes = [0; 16];
    for (byte, pair) in bytes.iter_mut().zip(digits.as_chunks::<2>().0) {
        *byte = pair[0] << 4 | pair[1];
    }
    Some(Guid(bytes))
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}
