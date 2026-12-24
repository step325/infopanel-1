//! The one rule about links, for a program that runs as administrator in a folder anyone
//! of the user can write: nothing is written, moved or removed unless every folder on the
//! way is a real one. A link or junction put there would lead the program, with its
//! rights, to whatever it points to.
//!
//! The look and the act are two steps: a folder swapped between them is not seen. That
//! is left to the protection Windows offers, where it has one.

use std::fs::{self, Metadata};
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::StoreError;
use crate::error::io_error;

/// `FILE_ATTRIBUTE_REPARSE_POINT` of Windows: junctions, links and every other entry the
/// system sends elsewhere.
const REPARSE_POINT: u32 = 0x400;

/// What stands at a path, seen without following it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    Nothing,
    Folder,
    File,
    /// A link, a reparse point, or a kind unknown to this program.
    Barred,
}

/// How what is at a path is seen: the disk, or a made-up one in the tests.
type Look<'a> = dyn Fn(&Path) -> io::Result<Entry> + 'a;
/// How a folder is made.
type Make<'a> = dyn Fn(&Path) -> io::Result<()> + 'a;

/// The entry these facts describe.
pub(crate) fn entry(is_link: bool, attributes: u32, is_folder: bool, is_file: bool) -> Entry {
    if is_link || attributes & REPARSE_POINT != 0 {
        Entry::Barred
    } else if is_folder {
        Entry::Folder
    } else if is_file {
        Entry::File
    } else {
        Entry::Barred
    }
}

#[cfg(windows)]
fn attributes(data: &Metadata) -> u32 {
    std::os::windows::fs::MetadataExt::file_attributes(data)
}

/// Other systems have no attributes: their links are known by their type.
#[cfg(not(windows))]
fn attributes(_: &Metadata) -> u32 {
    0
}

/// What is at `path` on the disk. Only "not found" means nothing is there.
pub(crate) fn look(path: &Path) -> io::Result<Entry> {
    match fs::symlink_metadata(path) {
        Ok(data) => {
            let kind = data.file_type();
            let link = kind.is_symlink();
            Ok(entry(
                link,
                attributes(&data),
                kind.is_dir(),
                kind.is_file(),
            ))
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Entry::Nothing),
        Err(error) => Err(error),
    }
}

/// `root`, then each step down to `target`, both included. A target that is not plainly
/// inside `root` is refused.
pub(crate) fn levels(root: &Path, target: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let refused = || StoreError::LinkInTheWay(target.to_path_buf());
    let rest = target.strip_prefix(root).map_err(|_| refused())?;
    let mut next = root.to_path_buf();
    let mut found = vec![next.clone()];
    for part in rest.components() {
        let Component::Normal(name) = part else {
            return Err(refused());
        };
        next.push(name);
        found.push(next.clone());
    }
    Ok(found)
}

/// Looks at each folder in turn, and with `make` creates the missing ones, looking again
/// at what is there afterwards. `false` when one is missing and is not to be made.
pub(crate) fn folders(
    levels: &[PathBuf],
    look: &Look<'_>,
    make: Option<&Make<'_>>,
) -> Result<bool, StoreError> {
    for folder in levels {
        let seen = || look(folder).map_err(io_error("read", folder));
        let mut found = seen()?;
        if found == Entry::Nothing {
            let Some(make) = make else {
                return Ok(false);
            };
            match make(folder) {
                // Made meanwhile by someone else: the look says by whom it is taken.
                Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                    return Err(io_error("create", folder)(error));
                }
                _ => found = seen()?,
            }
        }
        if found != Entry::Folder {
            return Err(StoreError::LinkInTheWay(folder.clone()));
        }
    }
    Ok(true)
}

/// Refuses a `path` that is there and is neither a plain file nor a folder.
pub(crate) fn not_barred(path: &Path) -> Result<(), StoreError> {
    match look(path).map_err(io_error("read", path))? {
        Entry::Barred => Err(StoreError::LinkInTheWay(path.to_path_buf())),
        _ => Ok(()),
    }
}

/// Whether `path`, of anywhere, is reached and is itself without any link. For what a
/// profile names, which the program reads with rights the user may not have: a path that
/// is relative or climbs is refused too.
pub(crate) fn no_link_anywhere(path: &Path) -> Result<(), StoreError> {
    let climbs = path.components().any(|part| part == Component::ParentDir);
    if !path.is_absolute() || climbs {
        return Err(StoreError::LinkInTheWay(path.to_path_buf()));
    }
    let start = path
        .components()
        .take_while(|part| matches!(part, Component::Prefix(_) | Component::RootDir));
    let mut steps = levels(&start.collect::<PathBuf>(), path)?;
    steps.pop();
    if folders(&steps, &look, None)? {
        not_barred(path)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
