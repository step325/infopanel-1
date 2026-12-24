//! Masks, in a diagnostic sample, what could identify the PC or its owner.

use super::{CodePage, Header};

/// Where the two names of a sensor group are, and their length. Only HWiNFO's own name
/// starts with the computer name; the custom one is whatever the user typed.
const DEFAULT_NAME: usize = 8;
const CUSTOM_NAME: usize = 136;
const NAME: usize = 128;
/// Shorter texts are not worth it and would garble the sample.
const SHORTEST_NAME: usize = 3;
const SHORTEST_SERIAL: usize = 8;

/// Overwrites with `x`, wherever they occur after the header, the names in `private`,
/// the computer names in brackets that start a group name and the serial numbers in
/// parentheses, ignoring ASCII case. Each is looked for both in `code_page` and in UTF-8.
/// Lengths and offsets do not change. `false` if the bytes cannot be read: then only the
/// names in `private` are masked, which need no header to be found.
pub(crate) fn scrub(bytes: &mut [u8], private: &[String], code_page: CodePage) -> bool {
    let header = Header::parse(bytes)
        .ok()
        .filter(|header| header.required_len() <= bytes.len());
    let mut secrets: Vec<Vec<u8>> = private
        .iter()
        .flat_map(|name| forms(name, code_page))
        .collect();
    for field in header.iter().flat_map(|h| named_by_groups(bytes, h)) {
        secrets.extend(forms(&code_page.decode(&field), code_page));
        secrets.push(field);
    }
    // Longest first, so that a secret containing another one is masked whole.
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    if let Some(body) = bytes.get_mut(Header::SIZE..) {
        for secret in secrets.iter().filter(|s| s.len() >= SHORTEST_NAME) {
            mask(body, secret);
        }
    }
    header.is_some()
}

/// The computer names and serial numbers in the group names, as written there.
fn named_by_groups(bytes: &[u8], header: &Header) -> Vec<Vec<u8>> {
    let mut found = Vec::new();
    let groups = header.sensors;
    for group in 0..groups.count {
        let block = groups.offset + group * groups.stride;
        let name = |at: usize| {
            let field = &bytes[block + at..block + at + NAME];
            field.split(|&b| b == 0).next().unwrap_or_default()
        };
        found.extend(computer_name(name(DEFAULT_NAME)));
        found.extend(serials(name(DEFAULT_NAME)));
        found.extend(serials(name(CUSTOM_NAME)));
    }
    found
}

/// The ways `secret` may be written: in UTF-8 and in the ANSI code page, also all in one
/// case, because only ASCII letters are matched ignoring case.
fn forms(secret: &str, code_page: CodePage) -> impl Iterator<Item = Vec<u8>> {
    let cases = [
        secret.to_owned(),
        secret.to_lowercase(),
        secret.to_uppercase(),
    ];
    cases.into_iter().flat_map(move |text| {
        let ansi = code_page.encode(&text);
        [Some(text.into_bytes()), ansi].into_iter().flatten()
    })
}

fn computer_name(text: &[u8]) -> Option<Vec<u8>> {
    let rest = text.strip_prefix(b"[")?;
    let end = rest.iter().position(|&b| b == b']')?;
    Some(rest[..end].to_vec())
}

/// Texts in parentheses that look like serial numbers: long, no spaces, with digits.
fn serials(text: &[u8]) -> impl Iterator<Item = Vec<u8>> {
    text.split(|&b| b == b'(')
        .skip(1)
        .filter_map(|part| {
            let end = part.iter().position(|&b| b == b')')?;
            Some(&part[..end])
        })
        .filter(|inside| {
            inside.len() >= SHORTEST_SERIAL
                && !inside.contains(&b' ')
                && inside.iter().any(u8::is_ascii_digit)
        })
        .map(<[u8]>::to_vec)
}

fn mask(bytes: &mut [u8], secret: &[u8]) {
    let mut at = 0;
    while at + secret.len() <= bytes.len() {
        if bytes[at..at + secret.len()].eq_ignore_ascii_case(secret) {
            bytes[at..at + secret.len()].fill(b'x');
            at += secret.len();
        } else {
            at += 1;
        }
    }
}
