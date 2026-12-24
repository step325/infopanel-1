//! The judge of folders that a test makes up.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ip_app::Guard;

/// Refuses every folder that is, or holds, one whose name has "Loose", and notes those
/// it is asked to make private.
#[derive(Debug)]
pub(super) struct Judge(pub(super) Arc<Mutex<Vec<PathBuf>>>);

fn loose(folder: &Path) -> bool {
    let named = folder.file_name().unwrap_or_default().to_string_lossy();
    if named.contains("Loose") {
        return true;
    }
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.map(|e| e.path()).any(|path| loose(&path))
}

impl Guard for Judge {
    /// A shared folder with `FOREIGN` in it is set aside; with `STUCK`, refused.
    fn settle(&self, shared: &Path) -> Result<Option<PathBuf>, String> {
        if shared.join("STUCK").exists() {
            let name = shared.display();
            return Err(format!("{name} cannot be replaced: delete or rename it"));
        }
        if !shared.join("FOREIGN").exists() {
            return Ok(None);
        }
        let aside = shared.with_file_name("infopanel-rs.set-aside-1");
        fs::rename(shared, &aside).map_err(|error| error.to_string())?;
        Ok(Some(aside))
    }

    fn prepare(&self, folder: &Path) -> Result<(), String> {
        fs::create_dir_all(folder).map_err(|error| error.to_string())
    }

    fn private(&self, folder: &Path) -> Result<(), String> {
        self.0.lock().unwrap().push(folder.to_path_buf());
        self.prepare(folder)?;
        self.tree(folder)
    }

    fn folder(&self, _: &Path) -> Result<(), String> {
        Ok(())
    }

    fn tree(&self, folder: &Path) -> Result<(), String> {
        if loose(folder) {
            return Err(format!("{} can be written by others", folder.display()));
        }
        Ok(())
    }
}
