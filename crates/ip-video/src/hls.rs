//! FFmpeg reads a file that starts with `#EXTM3U` by itself, whatever its name, and opens
//! what it names: on Windows a path of a server too. So such a list, and those it names,
//! are read here first.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;

use crate::VideoError;
use crate::playlist::read;

const HEADER: &str = "#EXTM3U";
/// Longest list that is checked; a longer one is refused.
const LONGEST: u64 = 4 * 1024 * 1024;
/// Most files that lists may name, all of them together.
const MOST_ENTRIES: usize = 100_000;

/// The text of `file` if FFmpeg would take it for a list. A file that cannot be opened is
/// left for FFmpeg to report.
fn list_text(file: &Path) -> Result<Option<String>, VideoError> {
    // A byte order mark ahead of the header too.
    let head = (HEADER.len() + '\u{feff}'.len_utf8()) as u64;
    let starts = |text: &str| text.trim_start_matches('\u{feff}').starts_with(HEADER);
    if !file.is_file() || !read(file, head).is_ok_and(|text| starts(&text)) {
        return Ok(None);
    }
    let text = read(file, LONGEST + 1)?;
    match text.len() as u64 > LONGEST {
        true => Err(VideoError::Unreadable {
            file: file.to_owned(),
            reason: "the list is too long to be checked".to_owned(),
        }),
        false => Ok(Some(text)),
    }
}

/// The value of each `URI=` of a tag, between quotes or up to a comma.
fn addresses(tag: &str) -> impl Iterator<Item = &str> {
    tag.split("URI=").skip(1).map(|rest| {
        let (value, end) = match rest.strip_prefix('"') {
            Some(quoted) => (quoted, '"'),
            None => (rest, ','),
        };
        value.split(end).next().unwrap_or_default()
    })
}

/// What a list names. FFmpeg ends a line at a lone CR too.
fn entries(text: &str) -> impl Iterator<Item = &str> {
    let lines = text.split(['\r', '\n', '\0']).map(str::trim);
    lines.flat_map(|line| {
        let tag = line.starts_with('#');
        let plain = (!tag).then_some(line);
        let inside = tag.then(|| addresses(line)).into_iter().flatten();
        plain.into_iter().chain(inside).filter(|e| !e.is_empty())
    })
}

/// The protocol of an entry, as FFmpeg would read it; a drive letter is not one.
fn protocol(entry: &str) -> Option<&str> {
    let (name, _) = entry.split_once(':')?;
    let part = |c: char| c.is_ascii_alphanumeric() || "+-._,=".contains(c);
    (name.len() > 1 && name.chars().all(part)).then_some(name)
}

/// The file an entry of a list in `folder` stands for, `None` for data written in place,
/// or an error if it leads away. Only `file` and `data` are protocols that stay here.
fn local(entry: &str, folder: &Path) -> Result<Option<PathBuf>, ()> {
    if is_remote_or_device(entry) {
        return Err(());
    }
    match protocol(entry) {
        None => {
            let joined = folder.join(entry);
            match is_remote_or_device(&joined.to_string_lossy()) {
                true => Err(()),
                false => Ok(Some(joined)),
            }
        }
        Some(name) if name.eq_ignore_ascii_case("data") => Ok(None),
        Some(name) if name.eq_ignore_ascii_case("file") => {
            Ok(Some(folder.join(&entry[name.len() + 1..])))
        }
        Some(_) => Err(()),
    }
}

/// Refuses `target`, opened for `asked`, if it is a list that leads to a server or a
/// device, directly or through the lists it names.
pub(crate) fn check(target: &Path, asked: &Path) -> Result<(), VideoError> {
    let refused = || VideoError::NetworkList(asked.to_owned());
    let mut seen = HashSet::new();
    let mut pending = vec![target.to_owned()];
    while let Some(file) = pending.pop() {
        let Some(text) = list_text(&file)? else {
            continue;
        };
        let folder = file.parent().unwrap_or_else(|| Path::new(""));
        for entry in entries(&text) {
            let Some(next) = local(entry, folder).map_err(|()| refused())? else {
                continue;
            };
            if seen.len() >= MOST_ENTRIES {
                return Err(refused());
            }
            if seen.insert(next.clone()) {
                pending.push(next);
            }
        }
    }
    Ok(())
}
