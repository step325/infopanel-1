//! The writes, moves and removals of the data folder, each behind the rule about links.
//! Without the strict mode they are the plain ones.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::atomic::read_optional;
use crate::error::io_error;
use crate::guard::{Entry, folders, levels, look, not_barred};
use crate::layout::leads_to;
use crate::{DataDir, StoreError};

impl DataDir {
    /// To be called before `target`, a file of the data folder, is created, written or
    /// replaced, also by who writes there beside the store. The folders missing above it
    /// are made. In the strict mode a link or junction among the data folder, the folders
    /// down to `target` or at `target` itself refuses, as does a `target` that is not in
    /// the data folder, and a data folder that no longer leads where it did.
    pub fn prepare_write(&self, target: &Path) -> Result<(), StoreError> {
        if !self.is_strict() {
            return make_all(target.parent().unwrap_or(Path::new(".")));
        }
        let mut steps = levels(self.root(), target)?;
        steps.pop();
        self.make_each(&steps)?;
        not_barred(target)
    }

    /// The check of [`DataDir::prepare_write`] with nothing made: to be called before
    /// `target` is removed or moved away, and before what it holds is copied.
    pub fn check_no_link(&self, target: &Path) -> Result<(), StoreError> {
        if !self.is_strict() {
            return Ok(());
        }
        self.still_leads()?;
        let mut steps = levels(self.root(), target)?;
        steps.pop();
        if folders(&steps, &look, None)? {
            not_barred(target)?;
        }
        Ok(())
    }

    /// Makes `folder`, of the data folder, and those above it.
    pub(crate) fn prepare_folder(&self, folder: &Path) -> Result<(), StoreError> {
        if !self.is_strict() {
            return make_all(folder);
        }
        self.make_each(&levels(self.root(), folder)?)
    }

    /// A folder above the data folder can be swapped for a link while the program runs:
    /// nothing is done once the data folder leads elsewhere than when it was opened.
    pub(crate) fn still_leads(&self) -> Result<(), StoreError> {
        let Some(led) = &self.led else {
            return Ok(());
        };
        // Before the comparison, which a link to nowhere would pass. What cannot be told
        // now, as with a disk taken away, may pass later: only a folder that leads
        // elsewhere is a link to remove.
        let whole = std::path::absolute(self.root()).map_err(io_error("reach", self.root()))?;
        followable(&whole).map_err(io_error("reach", self.root()))?;
        if leads_to(self.root()) != *led {
            return Err(StoreError::LinkInTheWay(self.root().to_path_buf()));
        }
        Ok(())
    }

    /// The content of a file of the data folder, `None` when there is none. The one way to
    /// read there: in the strict mode nothing is read through a link, since what is read
    /// reaches the user, in the log or saved again.
    pub fn read(&self, path: &Path) -> Result<Option<Vec<u8>>, StoreError> {
        self.check_no_link(path)?;
        read_optional(path)
    }

    /// Writes `bytes` as a new file beside the data folder, `<folder>.suffix`. No folder is
    /// made, and the data folder must still lead where it did. A link at that name, or
    /// anything that is not a plain file, is left alone and nothing is written; so is a
    /// file that cannot be removed, which is an error.
    pub fn write_beside(&self, suffix: &str, bytes: &[u8]) -> Result<(), StoreError> {
        self.still_leads()?;
        let file = self.beside(suffix).root().to_path_buf();
        if !matches!(look(&file), Ok(Entry::Nothing | Entry::File)) {
            return Ok(());
        }
        match fs::remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(io_error("remove", &file)(error));
            }
            _ => {}
        }
        // Always a new file: whatever took the name meanwhile is not opened.
        File::create_new(&file)
            .and_then(|mut new| new.write_all(bytes))
            .map_err(io_error("write", &file))
    }

    /// Removes `<folder>.suffix`, as [`DataDir::write_beside`] wrote it: the data folder
    /// must still lead where it did, and only a plain file goes. One that is not there is
    /// removed already.
    pub fn remove_beside(&self, suffix: &str) -> Result<(), StoreError> {
        self.still_leads()?;
        let file = self.beside(suffix).root().to_path_buf();
        if !matches!(look(&file), Ok(Entry::File)) {
            return Ok(());
        }
        match fs::remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(io_error("remove", &file)(error))
            }
            _ => Ok(()),
        }
    }

    fn make_each(&self, steps: &[PathBuf]) -> Result<(), StoreError> {
        // Before anything is made: not even a folder is to appear where a link leads.
        self.still_leads()?;
        // Where the data folder is put is not judged here, only what is in it.
        let above = self.root().parent();
        if let Some(above) = above.filter(|path| !path.as_os_str().is_empty()) {
            make_all(above)?;
        }
        let make = |folder: &Path| fs::create_dir(folder);
        folders(steps, &look, Some(&make)).map(drop)
    }

    /// Moves a file or folder of the data folder to another place in it.
    pub(crate) fn rename(&self, from: &Path, to: &Path) -> Result<(), StoreError> {
        self.check_no_link(from)?;
        self.prepare_write(to)?;
        fs::rename(from, to).map_err(io_error("move", from))
    }

    /// Removes a file; one that is not there is removed already.
    pub(crate) fn remove_file(&self, path: &Path) -> Result<(), StoreError> {
        self.check_no_link(path)?;
        match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(io_error("remove", path)(error))
            }
            _ => Ok(()),
        }
    }

    /// Removes a folder with what it holds; the links inside go, not what they name.
    pub(crate) fn remove_tree(&self, folder: &Path) -> Result<(), StoreError> {
        self.check_no_link(folder)?;
        fs::remove_dir_all(folder).map_err(io_error("remove", folder))
    }
}

/// Whether where each part of `path` leads can be told. A part that is there and does
/// not resolve, as a link to nowhere or a junction to a volume with no letter, could lead
/// anywhere, and a path is then compared as it is written: it is an error. A part not made
/// yet is none, unless it is the root itself, as a disk taken away.
pub fn followable(path: &Path) -> io::Result<()> {
    followable_on(path, &resolves)
}

/// Whether something is at `part`, and if so where it leads: one that is there and does
/// not resolve is an error whatever its kind.
fn resolves(part: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(part) {
        Ok(_) => part.canonicalize().map(|_| true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// [`followable`] over what `look` tells of each part.
fn followable_on(path: &Path, look: &dyn Fn(&Path) -> io::Result<bool>) -> io::Result<()> {
    let parts = path.ancestors().filter(|part| !part.as_os_str().is_empty());
    for part in parts {
        if !look(part)? && part.parent().is_none() {
            return Err(io::ErrorKind::NotFound.into());
        }
    }
    Ok(())
}

fn make_all(folder: &Path) -> Result<(), StoreError> {
    fs::create_dir_all(folder).map_err(io_error("create", folder))
}

#[cfg(test)]
#[path = "guarded_tests.rs"]
mod tests;
