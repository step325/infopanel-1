//! The name of an archive entry as the parts of a path that stays where it is put.

/// Names Windows keeps for devices, whatever the extension.
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// The parts of an entry name, split on both separators, or `None` if it could end up
/// anywhere else than under the folder it is extracted into.
pub(super) fn parts(name: &str) -> Option<Vec<String>> {
    let name = name.replace('\\', "/");
    if name.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for part in name.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if !is_file_name(part) {
            return None;
        }
        parts.push(part.to_owned());
    }
    Some(parts)
}

/// Whether Windows writes a file of exactly this name. `..` ends with a dot, and Windows
/// drops dots and spaces at the end of a name, so `.. ` would be `..` too.
fn is_file_name(part: &str) -> bool {
    let forbidden = |c: char| c.is_control() || "<>:\"|?*".contains(c);
    !part.ends_with(['.', ' ']) && !part.contains(forbidden) && !is_device(part)
}

fn is_device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).trim_end();
    let stem = stem.to_ascii_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        let digit = stem.strip_prefix(port).map(str::as_bytes);
        matches!(digit, Some([b'1'..=b'9']))
    });
    numbered || DEVICES.contains(&stem.as_str())
}
