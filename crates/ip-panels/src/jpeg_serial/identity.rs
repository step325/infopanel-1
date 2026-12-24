//! Who a panel says it is: the text a DS916 answers with (`JSD:80-136`).

/// The fields of `^(.{7})(\d{3,4})\*(\d{3,4})(\S*)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ds916Identity {
    /// Seven characters, such as `VMAXB16`.
    pub model: String,
    /// Native width.
    pub width: u32,
    /// Native height.
    pub height: u32,
    /// What follows the height.
    pub serial: String,
}

/// What a panel said at its last opening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JpegSerialIdentity {
    /// Model as the panel names it.
    pub model: Option<String>,
    /// Serial number, or the `uid` of a JL.
    pub serial: Option<String>,
    /// Firmware version of a JL.
    pub version: Option<String>,
    /// Width of the pictures sent.
    pub width: u32,
    /// Height of the pictures sent.
    pub height: u32,
}

fn digits(text: &[char]) -> usize {
    text.iter()
        .take_while(|letter| letter.is_ascii_digit())
        .count()
}

fn number(text: &[char]) -> Option<u32> {
    text.iter().collect::<String>().parse().ok()
}

/// Reads an identity; none if it does not match. A byte above 127 is read as
/// `?`, as .NET decodes ASCII.
#[must_use]
pub fn parse_ds916_identity(reply: &[u8]) -> Option<Ds916Identity> {
    let text = reply.iter().map(|&byte| match byte.is_ascii() {
        true => char::from(byte),
        false => '?',
    });
    let text: String = text.collect();
    let text: Vec<char> = text.trim_matches(['\0', '\r', '\n', ' ']).chars().collect();
    let model = text.get(..7)?;
    let rest = &text[7..];
    let first = digits(rest);
    if model.contains(&'\n') || !(3..=4).contains(&first) || rest.get(first) != Some(&'*') {
        return None;
    }
    let after = &rest[first + 1..];
    let second = digits(after).min(4);
    if second < 3 {
        return None;
    }
    let serial = after[second..]
        .iter()
        .take_while(|&&letter| !letter.is_ascii_whitespace() && letter != '\u{b}');
    Some(Ds916Identity {
        model: model.iter().collect(),
        width: number(&rest[..first])?,
        height: number(&after[..second])?,
        serial: serial.collect(),
    })
}
