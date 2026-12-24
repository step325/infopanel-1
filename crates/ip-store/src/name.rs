//! File names that are safe on Windows, wherever the file is written.

/// Characters Windows does not allow in a file name, control characters aside
/// (`Path.GetInvalidFileNameChars`).
const INVALID: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
/// Names of devices, which Windows takes for the device whatever follows the dot.
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        let number = stem.strip_prefix(port);
        number.is_some_and(|n| n.len() == 1 && ('1'..='9').any(|d| n.starts_with(d)))
    });
    numbered || DEVICES.contains(&stem.as_str())
}

/// Whether `name` is one plain file name, which cannot lead elsewhere. Characters that
/// only Windows refuses, such as `?`, are left to the system.
pub(crate) fn is_safe(name: &str) -> bool {
    !name.is_empty()
        // Windows drops them, so `..` or `a.` would name something else.
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':'])
        && !name.contains(char::is_control)
        && !is_device(name)
}

/// `name` with what a file name cannot hold replaced by `_`
/// (`PathExtensions.SanitizeFileName` on Windows).
pub(crate) fn sanitize(name: &str) -> String {
    let bad = |c: char| c < ' ' || INVALID.contains(&c);
    name.chars().map(|c| if bad(c) { '_' } else { c }).collect()
}
