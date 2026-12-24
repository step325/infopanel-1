//! What keeps the data folder from growing without end: damaged lists the user is done
//! with, old trash and the temporary files of a program that was killed.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ip_model::Guid;

use crate::aside::{all_aside, kept_aside, now};
use crate::prune::entries;
use crate::trash::{PruneReport, Trash};
use crate::{DataDir, Store, StoreError};

/// Whether the text is a number and nothing else.
fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// When a folder of the trash was made, from its name: `seconds` or `seconds-n`.
fn made_at(folder: &Path) -> Option<u64> {
    let name = folder.file_name()?.to_str()?;
    let (seconds, number) = name.split_once('-').unwrap_or((name, "2"));
    (is_number(seconds) && is_number(number)).then(|| seconds.parse().ok())?
}

/// Whether the name is one `temporary_of` makes: `name.process-n.tmp`.
fn is_temporary(name: &str) -> bool {
    let tag = name.strip_suffix(".tmp").and_then(|s| s.rsplit_once('.'));
    let numbers = tag.and_then(|(_, tag)| tag.split_once('-'));
    numbers.is_some_and(|(process, n)| is_number(process) && is_number(n))
}

/// Whether the name is that of the folder an import extracts into.
fn is_staging(name: &str) -> bool {
    let id = name.strip_prefix("import-");
    let id = id.and_then(|rest| rest.strip_suffix(".tmp"));
    id.is_some_and(|id| id.parse::<Guid>().is_ok())
}

/// Removes the temporary files directly in `folder`; links are not followed. One the
/// system holds on to is tried again at the next start.
fn sweep(dir: &DataDir, folder: &Path) -> Result<usize, StoreError> {
    dir.check_no_link(folder)?;
    let mut removed = 0;
    for path in entries(folder)? {
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(name) = name else { continue };
        let Ok(found) = fs::symlink_metadata(&path) else {
            continue;
        };
        let gone = if found.is_file() && is_temporary(name) {
            dir.remove_file(&path).is_ok()
        } else {
            found.is_dir() && is_staging(name) && dir.remove_tree(&path).is_ok()
        };
        removed += usize::from(gone);
    }
    Ok(removed)
}

impl Store {
    /// The latest damaged copy of `profiles.xml` still kept, if any: while there is one
    /// nothing is pruned, and the user is to be told.
    pub fn damaged_list_copy(&self) -> Result<Option<PathBuf>, StoreError> {
        let list = self.dir().profile_list();
        self.dir().check_no_link(&list)?;
        kept_aside(&list)
    }

    /// Moves every damaged copy of `profiles.xml` to the trash, so that pruning works
    /// again. Only after the user has been told: what those lists alone name is then
    /// swept by the next [`Store::prune`].
    pub fn dismiss_damaged_list(&self) -> Result<PruneReport, StoreError> {
        let trash = Trash::new(self.dir());
        let mut report = PruneReport::default();
        for copy in all_aside(&self.dir().profile_list())? {
            trash.take(&copy, &mut report);
        }
        Ok(report)
    }

    /// Deletes for good the folders of the trash older than `age`, and says how many.
    pub fn empty_trash(&self, age: Duration) -> Result<usize, StoreError> {
        let limit = now().saturating_sub(age.as_secs());
        let mut removed = 0;
        let trash = self.dir().root().join("trash");
        self.dir().check_no_link(&trash)?;
        for path in entries(&trash)? {
            let old = made_at(&path).is_some_and(|made| made < limit);
            let folder = fs::symlink_metadata(&path).is_ok_and(|found| found.is_dir());
            if old && folder {
                removed += usize::from(self.dir().remove_tree(&path).is_ok());
            }
        }
        Ok(removed)
    }

    /// Deletes what an interrupted save, copy or import left, and says how many. To be
    /// called at start, by the only instance, before anything is written.
    pub fn remove_leftovers(&self) -> Result<usize, StoreError> {
        let dir = self.dir();
        let mut folders = vec![dir.root().to_path_buf(), dir.profiles(), dir.autosaves()];
        folders.extend(entries(&dir.assets_root())?);
        let mut removed = 0;
        for folder in folders {
            removed += sweep(dir, &folder)?;
        }
        Ok(removed)
    }
}
