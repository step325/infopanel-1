//! Masks, in a diagnostic sample, what could identify the PC or its owner.

use super::named::Named;
use super::pattern::Pattern;
use super::{CodePage, Header};

/// Shorter names are not worth it and would garble the sample.
const SHORTEST_NAME: usize = 3;

/// What became of one memory.
#[derive(Debug, Default)]
pub(crate) struct Scrubbed {
    /// Bytes the header describes; `None` if the memory could not be understood.
    pub(crate) understood: Option<usize>,
    /// Texts in parentheses left as they are.
    pub(crate) skipped: Vec<String>,
    /// Private names that the code page of the PC cannot write.
    pub(crate) unsearched: Vec<String>,
}

/// Overwrites with `x`, wherever they occur after the header, the names in `private`, the
/// computer names in brackets that start a group name and the serial numbers in
/// parentheses, whatever their case. Each is looked for both in the code page with number
/// `code_page` and in UTF-8. Lengths and offsets do not change. If the bytes cannot be
/// understood, only the names in `private` are masked, header included.
pub(crate) fn scrub(bytes: &mut [u8], private: &[String], code_page: u32) -> Scrubbed {
    let header = Header::parse(bytes)
        .ok()
        .filter(|header| header.required_len() <= bytes.len());
    let known = CodePage::from_number(code_page);
    let code_page = known.unwrap_or_default();
    let mut out = Scrubbed {
        understood: header.map(|h| h.required_len()),
        ..Scrubbed::default()
    };
    let mut patterns = Vec::new();
    for name in private {
        let (ansi, utf8) = forms(name, code_page);
        // With a code page not supported, only ASCII is surely written as expected.
        if ansi.is_none() || (known.is_none() && !name.is_ascii()) {
            out.unsearched.push(name.clone());
        }
        patterns.extend([ansi, utf8].into_iter().flatten());
    }
    let named = header.map_or_else(Named::default, |h| Named::read(bytes, &h));
    for secret in &named.secrets {
        let (ansi, utf8) = forms(&code_page.decode(&secret.bytes), code_page);
        let all = [Some(Pattern::bytes(&secret.bytes)), ansi, utf8];
        patterns.extend(all.into_iter().flatten().map(|p| p.keeping(secret.keep)));
    }
    patterns.retain(|p| p.has_context() || p.shortest() >= SHORTEST_NAME);
    // Longest first, so that a secret containing another one is masked whole.
    patterns.sort_by_key(|p| std::cmp::Reverse(p.shortest()));
    let from = header.map_or(0, |_| Header::SIZE);
    if let Some(body) = bytes.get_mut(from..) {
        patterns.iter().for_each(|p| p.mask(body));
    }
    let masked = |text: &Vec<u8>| named.secrets.iter().any(|s| s.bytes == *text);
    let left = named.skipped.iter().filter(|text| !masked(text));
    out.skipped = left.map(|t| code_page.decode(t).to_string()).collect();
    out
}

/// `text` in the ANSI code page and in UTF-8.
fn forms(text: &str, code_page: CodePage) -> (Option<Pattern>, Option<Pattern>) {
    (
        Pattern::text(text, |t| code_page.encode(t)),
        Pattern::text(text, |t| Some(t.as_bytes().to_vec())),
    )
}
