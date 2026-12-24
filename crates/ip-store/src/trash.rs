//! Where orphan files go: `trash/<seconds since 1970>/`, with their relative paths.

use std::fs;
use std::path::{Path, PathBuf};

use ip_model::Guid;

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
pub(crate) struct Trash {
    root: PathBuf,
    folder: PathBuf,
}

impl Trash {
    pub(crate) fn new(root: &Path) -> Self {
        let folder = free_name(root.join("trash").join(now().to_string()));
        Self {
            root: root.to_path_buf(),
            folder,
        }
    }

    /// Moves `path`, which is under the data folder.
    pub(crate) fn take(&self, path: &Path, report: &mut PruneReport) {
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        let target = free_name(self.folder.join(relative));
        let parent = target.parent().unwrap_or(&self.folder);
        let moved = fs::create_dir_all(parent).and_then(|()| fs::rename(path, &target));
        match moved {
            Ok(()) => report.moved.push(target),
            Err(_) => report.failed.push(path.to_path_buf()),
        }
    }
}
