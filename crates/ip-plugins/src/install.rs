//! Installing, updating and removing the added plugins (`PluginMonitor.cs:106-248`).
//!
//! The original extracts over the installed folder after checking the first entry only.
//! Here every entry is checked, the archive is extracted beside the plugins and the two
//! folders are swapped, so that a failure leaves the installed plugin as it was.
//!
//! The host of a plugin must be stopped before it is updated or removed, or Windows keeps
//! its DLLs locked. One install at a time.

mod apply;
mod error;
mod extract;
mod path;
mod plan;
mod remove;
mod swap;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

pub use apply::{Installed, OpenedArchive, install_archive, install_pending_zips, install_zip};
pub use error::InstallError;
pub use plan::{ArchivePlan, HOST_RUNTIME, Limits, inspect_archive};
pub use remove::{recover_installs, uninstall_plugin};
pub(crate) use swap::installed_folder;

/// Folder an archive is extracted into before it takes its place.
const STAGING: &str = ".staging.";
/// The previous folder of a plugin, while the new one takes its place.
const OLD: &str = ".old.";
/// A folder being deleted.
const REMOVED: &str = ".removed.";

/// Whether a folder of the plugin folder is one of ours and not a plugin.
pub(crate) fn is_leftover(name: &str) -> bool {
    [STAGING, OLD, REMOVED]
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// A folder of `external` that does not exist yet, starting with `prefix`.
fn unused_folder(external: &Path, prefix: &str, name: &str) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    external.join(format!("{prefix}{name}.{}-{number}", std::process::id()))
}

/// Gets `folder`, of the plugin `name`, out of the way under a name that is never put back,
/// and deletes what it can of it; `recover_installs` deletes the rest.
fn discard(external: &Path, folder: &Path, name: &str) -> io::Result<()> {
    let aside = unused_folder(external, REMOVED, name);
    fs::rename(folder, &aside)?;
    let _ = fs::remove_dir_all(aside);
    Ok(())
}
