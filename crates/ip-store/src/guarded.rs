//! The writes, moves and removals of the data folder, each behind the rule about links.
//! Without the strict mode they are the plain ones.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::error::io_error;
use crate::guard::{folders, levels, look, not_barred};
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
    fn still_leads(&self) -> Result<(), StoreError> {
        match &self.led {
            Some(led) if leads_to(self.root()) != *led => {
                Err(StoreError::LinkInTheWay(self.root().to_path_buf()))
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

fn make_all(folder: &Path) -> Result<(), StoreError> {
    fs::create_dir_all(folder).map_err(io_error("create", folder))
}
