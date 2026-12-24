//! What the text of a path says, before anything touches the disk.
//!
//! Paths come from lists and profiles written by others, and are meant for Windows:
//! opening `\\server\share\x` there logs in to the server by itself and hands it the
//! credentials of the user. Only the text is looked at, so the answer is the same on every
//! system.

/// Names of devices, which Windows takes for the device whatever follows the dot.
const DEVICES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// Windows reads either one as the separator of folders.
fn is_separator(c: char) -> bool {
    matches!(c, '\\' | '/')
}

fn separators_at_start(text: &str) -> usize {
    text.chars().take_while(|&c| is_separator(c)).count()
}

/// Two separators (a server, `\\?\` or `\\.\`), or the `\??\` of the object manager.
fn leaves_the_drives(path: &str) -> bool {
    let mut start = path.chars();
    let head = [start.next(), start.next(), start.next(), start.next()];
    match head {
        [Some(a), Some(b), ..] if is_separator(a) && is_separator(b) => true,
        [Some(a), Some('?'), Some('?'), Some(b)] => is_separator(a) && is_separator(b),
        _ => false,
    }
}

/// What follows `file:`, if the path is such an address.
fn after_file_scheme(path: &str) -> Option<&str> {
    let (scheme, rest) = path.split_at_checked("file:".len())?;
    scheme.eq_ignore_ascii_case("file:").then_some(rest)
}

/// A `file:` address that names another computer, as its host or as a path after it.
fn is_remote_url(rest: &str) -> bool {
    match separators_at_start(rest) {
        2 => {
            let address = &rest[2..];
            let end = address.find(is_separator).unwrap_or(address.len());
            let (host, path) = address.split_at(end);
            let local = host.is_empty() || host.eq_ignore_ascii_case("localhost");
            !local || leaves_the_drives(path)
        }
        // `file:///C:/x` has three; past them a path of its own begins.
        count => count > 3,
    }
}

/// Whether the path leads to another computer or to a device: a UNC path (`\\server\…`,
/// with either separator), `\\?\…`, `\\.\…`, `\??\…`, or a `file:` address of another
/// host. A share mapped to a drive letter is not told apart from a disk, and is allowed.
pub fn is_remote_or_device(path: &str) -> bool {
    leaves_the_drives(path) || after_file_scheme(path).is_some_and(is_remote_url)
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        let number = stem.strip_prefix(port);
        number.is_some_and(|n| n.len() == 1 && ('1'..='9').any(|d| n.starts_with(d)))
    });
    numbered || DEVICES.contains(&stem.as_str())
}

/// Whether `name` is one plain file name, which cannot lead elsewhere: not empty, with no
/// separator, `:`, `..` or control character, not the name of a device, and not ending
/// with a dot or a space, which Windows drops. The rule of `ip-store`, and no `..`
/// anywhere.
pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':'])
        && !name.contains("..")
        && !name.contains(char::is_control)
        && !is_device(name)
}
