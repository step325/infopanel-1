//! What the first start takes from the folder of the C# program.

use std::fs;
use std::path::Path;

use ip_model::Guid;

use crate::atomic::copy_new;
use crate::error::io_error;
use crate::first_settings::{copy_settings, is_settings};
use crate::guard::{Entry, look};
use crate::media::is_media;
use crate::{DataDir, FirstRun, StoreError};

/// What the C# program and its Linux port keep that this program must not take over:
/// logs, downloaded installers, the account token and the files of a running instance.
const LEFT_BEHIND: [&str; 5] = ["logs", "updates", "auth.bin", ".lock", ".show-request"];
/// Far deeper than the program goes; stops a loop of symbolic links.
const DEEPEST: usize = 16;

/// Whether an entry of the original folder is left where it is.
fn left_behind(name: &str, depth: usize) -> bool {
    let at_root = depth == 0
        && LEFT_BEHIND
            .iter()
            .any(|left| name.eq_ignore_ascii_case(left));
    at_root || name.to_ascii_lowercase().ends_with(".tmp")
}

/// Where the copy is.
#[derive(Clone, Copy, Default)]
struct Place {
    depth: usize,
    /// Under `assets`, where only images and videos go.
    assets: bool,
    /// The folder `profiles`, of the elements of each profile.
    profiles: bool,
}

/// Whether without this entry the user would find the program as new, or a profile empty.
fn essential(name: &str, place: Place) -> bool {
    let at_root = |wanted: &str| place.depth == 0 && name.eq_ignore_ascii_case(wanted);
    let items = place.profiles && name.to_ascii_lowercase().ends_with(".xml");
    // The folder of the pictures, of all profiles or of one.
    let of_one = place.assets && place.depth == 1 && name.parse::<Guid>().is_ok();
    let pictures = at_root("assets") || of_one;
    at_root("settings.xml") || at_root("profiles.xml") || at_root("profiles") || items || pictures
}

/// The refusal for what stands at `link` in the folder of the C# program.
fn barred_original(link: &Path, data: &Path) -> StoreError {
    StoreError::LinkInTheOriginal {
        link: link.to_path_buf(),
        data: data.to_path_buf(),
    }
}

/// Whether there is a folder of the C# program to copy. In the strict mode a link in its
/// place, or what cannot be looked at, is a refusal and not the absence of one.
pub(crate) fn is_there(data: &DataDir, original: &Path) -> Result<bool, StoreError> {
    if !data.is_strict() {
        return Ok(original.is_dir());
    }
    match look(original) {
        Ok(Entry::Folder) => Ok(true),
        Ok(Entry::Nothing | Entry::File) => Ok(false),
        Ok(Entry::Barred) | Err(_) => Err(barred_original(original, data.root())),
    }
}

/// The copy under way, into the folder it is made in.
struct Copying<'a> {
    into: &'a DataDir,
    /// The data folder the copy is for, to name in a refusal.
    data: &'a Path,
    files: usize,
    skipped: usize,
}

impl Copying<'_> {
    /// Whether the entry is one the program must not read for the user: a link, or what
    /// cannot be told apart from one.
    fn barred(&self, source: &Path) -> bool {
        self.into.is_strict() && !matches!(look(source), Ok(Entry::File | Entry::Folder))
    }

    /// Copies what a folder holds; links are followed only out of the strict mode.
    fn tree(&mut self, from: &Path, to: &Path, place: Place) -> Result<(), StoreError> {
        self.into.prepare_folder(to)?;
        for entry in fs::read_dir(from).map_err(io_error("list", from))? {
            let entry = entry.map_err(io_error("list", from))?;
            let (source, target) = (entry.path(), to.join(entry.file_name()));
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if left_behind(&name, place.depth) {
                continue;
            }
            if self.barred(&source) {
                if essential(&name, place) {
                    return Err(barred_original(&source, self.data));
                }
                self.skipped += 1;
                continue;
            }
            // A link that leads nowhere has nothing to copy.
            let Ok(found) = fs::metadata(&source) else {
                continue;
            };
            if found.is_file() {
                self.file(&source, &target, place)?;
            } else if found.is_dir() && place.depth < DEEPEST {
                let top = |wanted| place.depth == 0 && name.eq_ignore_ascii_case(wanted);
                let below = Place {
                    depth: place.depth + 1,
                    assets: place.assets || top("assets"),
                    profiles: top("profiles"),
                };
                self.tree(&source, &target, below)?;
            }
        }
        Ok(())
    }

    fn file(&mut self, source: &Path, target: &Path, place: Place) -> Result<(), StoreError> {
        let name = source.file_name().and_then(|name| name.to_str());
        if place.assets && !name.is_some_and(is_media) {
            self.skipped += 1;
            return Ok(());
        }
        self.into.prepare_write(target)?;
        let settings = place.depth == 0 && name.is_some_and(is_settings);
        let copy = if settings { copy_settings } else { copy_new };
        copy(source, target).map_err(io_error("copy", source))?;
        self.files += 1;
        Ok(())
    }
}

/// Copies `original` into the folder of `into`, the place where the copy for `data` is
/// made, and says what was done.
pub(crate) fn copy_original(
    into: &DataDir,
    data: &Path,
    original: &Path,
) -> Result<FirstRun, StoreError> {
    let mut copying = Copying {
        into,
        data,
        files: 0,
        skipped: 0,
    };
    copying.tree(original, into.root(), Place::default())?;
    let (files, skipped) = (copying.files, copying.skipped);
    Ok(match skipped {
        0 => FirstRun::Copied { files },
        _ => FirstRun::CopiedInPart { files, skipped },
    })
}
