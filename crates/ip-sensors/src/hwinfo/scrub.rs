//! Masks, in a diagnostic sample, what could identify the PC or its owner.

use super::Header;

/// Where the two names of a sensor group are, and their length. Only HWiNFO's own name
/// starts with the computer name; the custom one is whatever the user typed.
const DEFAULT_NAME: usize = 8;
const CUSTOM_NAME: usize = 136;
const NAME: usize = 128;
/// Shorter texts are not worth it and would garble the sample.
const SHORTEST_NAME: usize = 3;
const SHORTEST_SERIAL: usize = 8;

/// Overwrites with `x`, wherever they occur after the header, the computer names in
/// brackets that start a group name, the serial numbers in parentheses and the names in
/// `private`, ignoring ASCII case. Lengths and offsets do not change. `false`, and nothing touched, if the bytes
/// cannot be read.
pub(crate) fn scrub(bytes: &mut [u8], private: &[String]) -> bool {
    let Ok(header) = Header::parse(bytes) else {
        return false;
    };
    if header.required_len() > bytes.len() {
        return false;
    }
    let mut secrets: Vec<Vec<u8>> = private.iter().map(|n| n.as_bytes().to_vec()).collect();
    let groups = header.sensors;
    for group in 0..groups.count {
        let block = groups.offset + group * groups.stride;
        let name = |at: usize| {
            let field = &bytes[block + at..block + at + NAME];
            field.split(|&b| b == 0).next().unwrap_or_default()
        };
        secrets.extend(computer_name(name(DEFAULT_NAME)));
        secrets.extend(serials(name(DEFAULT_NAME)));
        secrets.extend(serials(name(CUSTOM_NAME)));
    }
    // Longest first, so that a secret containing another one is masked whole.
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.len()));
    for secret in secrets.iter().filter(|s| s.len() >= SHORTEST_NAME) {
        mask(&mut bytes[Header::SIZE..], secret);
    }
    true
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
