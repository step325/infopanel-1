//! Where orphan files go: `trash/<seconds since 1970>/`, with their relative paths.

use std::path::{Path, PathBuf};

use ip_model::Guid;

use crate::DataDir;
use crate::aside::{free_name, now};

/// What a pruning did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PruneReport {
    /// Where each orphan is now.
    pub moved: Vec<PathBuf>,
    /// Orphans the system did not let move.
    pub failed: Vec<PathBuf>,
    /// Profiles whose assets were not looked at, their files being missing or damaged.
    pub assets_kept: Vec<Guid>,
}

/// The folder one pruning moves into.
pub(crate) struct Trash<'a> {
    dir: &'a DataDir,
    folder: PathBuf,
}

impl<'a> Trash<'a> {
    pub(crate) fn new(dir: &'a DataDir) -> Self {
        let folder = free_name(dir.root().join("trash").join(now().to_string()));
        Self { dir, folder }
    }

    /// Moves `path`, which is under the data folder.
    pub(crate) fn take(&self, path: &Path, report: &mut PruneReport) {
        let relative = path.strip_prefix(self.dir.root()).unwrap_or(path);
        let target = free_name(self.folder.join(relative));
        match self.dir.rename(path, &target) {
            Ok(()) => report.moved.push(target),
            Err(_) => report.failed.push(path.to_path_buf()),
        }
    }
}
