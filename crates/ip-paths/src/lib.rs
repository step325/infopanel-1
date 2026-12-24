//! What the text of a path says, before anything touches the disk.
//!
//! Paths come from lists and profiles written by others, and are meant for Windows:
//! opening `\\server\share\x` there logs in to the server by itself and hands it the
//! credentials of the user. Only the text is looked at, so the answer is the same on every
//! system.

/// Names of devices, which Windows takes for the device whatever follows the dot.
const DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];
/// What numbers a port: Windows takes the superscripts 1, 2 and 3 too, and no other.
const PORTS: &str = "123456789¹²³";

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

/// A `file:` address that names another computer, as its host or as a path after it, or
/// that holds a `\??\` path.
fn is_remote_url(rest: &str) -> bool {
    match separators_at_start(rest) {
        // What is left is judged with one separator ahead of it.
        0 | 1 => leaves_the_drives(rest),
        2 => {
            let address = &rest[2..];
            let end = address.find(is_separator).unwrap_or(address.len());
            let (host, path) = address.split_at(end);
            let local = host.is_empty() || host.eq_ignore_ascii_case("localhost");
            !local || leaves_the_drives(path)
        }
        // `file:///C:/x`: the path begins at the third.
        3 => leaves_the_drives(&rest[2..]),
        // Past them begins a path of a server.
        _ => true,
    }
}

/// Whether the last part of the path is the name of a device, which Windows opens in any
/// folder: a serial port, or a console that never answers.
fn ends_in_device(path: &str) -> bool {
    let trimmed = path.trim_end_matches(is_separator);
    let last = trimmed.rsplit(is_separator).next().unwrap_or(trimmed);
    // `C:CON` is the device too, whatever stands for the drive, and so is `CON:`.
    let mut after = last.chars();
    let name = match (after.next(), after.next()) {
        (Some(_), Some(':')) => after.as_str(),
        _ => last,
    };
    is_device(name.split(':').next().unwrap_or(name))
}

/// Whether the path leads to another computer or to a device: a UNC path (`\\server\…`,
/// with either separator), `\\?\…`, `\\.\…`, `\??\…`, a `file:` address of another
/// host, or a path that ends in the name of a device (`CON`, `NUL.mp4`, `v\COM3`). A share
/// mapped to a drive letter is not told apart from a disk, and is allowed.
pub fn is_remote_or_device(path: &str) -> bool {
    leaves_the_drives(path)
        || after_file_scheme(path).is_some_and(is_remote_url)
        || ends_in_device(path)
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_uppercase();
    let numbered = ["COM", "LPT"].iter().any(|port| {
        let number = stem.strip_prefix(port);
        number.is_some_and(|n| n.chars().count() == 1 && n.chars().all(|d| PORTS.contains(d)))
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
