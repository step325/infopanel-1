use std::fmt;
use std::str::FromStr;

use crate::XmlValueError;

/// Hyphen positions in the `D` form.
const HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// Where the fields of the `D` form sit; .NET reads the last group as two fields.
const FIELDS: [(usize, usize); 6] = [(0, 8), (9, 13), (14, 18), (19, 23), (24, 28), (28, 36)];

/// How many of the first fields may carry a prefix.
const PREFIXABLE: usize = 5;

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
    /// either case and with any surrounding white space. As in .NET, a group of the
    /// hyphenated form (except the last eight digits) may start with `+`, `0x` or both.
    /// The rare `{0x...,{...}}` form that .NET also reads is refused.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        parse(text.trim()).ok_or_else(|| XmlValueError::new("Guid", text))
    }
}

fn parse(text: &str) -> Option<Guid> {
    let wrapped = [('{', '}'), ('(', ')')]
        .iter()
        .find_map(|&(open, close)| text.strip_prefix(open)?.strip_suffix(close));
    let body = wrapped.unwrap_or(text);
    if body.len() == 36 && HYPHENS.iter().all(|&i| body.as_bytes()[i] == b'-') {
        decode(&join(body)?)
    } else if wrapped.is_none() {
        decode(body)
    } else {
        None
    }
}

/// The digits of the hyphenated form, each group filled with zeros to its width.
fn join(body: &str) -> Option<String> {
    let mut digits = String::with_capacity(32);
    for (index, &(start, end)) in FIELDS.iter().enumerate() {
        let field = body.get(start..end)?;
        let text = if index < PREFIXABLE {
            without_prefix(field)
        } else {
            field
        };
        digits.extend(std::iter::repeat_n('0', field.len() - text.len()));
        digits.push_str(text);
    }
    Some(digits)
}

/// Drops the `+` and then the `0x` that .NET allows in front of a group.
fn without_prefix(field: &str) -> &str {
    let field = field.strip_prefix('+').unwrap_or(field);
    let hex = field.strip_prefix("0x");
    hex.or_else(|| field.strip_prefix("0X")).unwrap_or(field)
}

/// Turns exactly 32 hexadecimal digits into a `Guid`.
fn decode(digits: &str) -> Option<Guid> {
    if digits.len() != 32 {
        return None;
    }
    let values: Vec<u8> = digits
        .bytes()
        .map(|b| {
            char::from(b)
                .to_digit(16)
                .and_then(|d| u8::try_from(d).ok())
        })
        .collect::<Option<_>>()?;
    let mut bytes = [0; 16];
    for (byte, pair) in bytes.iter_mut().zip(values.as_chunks::<2>().0) {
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
