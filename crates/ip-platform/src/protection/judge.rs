//! The judgement of the place of a program, over what the system tells through [`Disk`].

use std::path::{Component, Path, PathBuf};

use super::{Security, first_unprotected, tree};
use crate::PlatformError;

/// What Windows says of a file or a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// The attributes of the file system, `FILE_ATTRIBUTE_*`.
    pub attributes: u32,
    /// Who owns it and who is granted what.
    pub security: Security,
}

/// What the judgement asks of the system. `None` is what cannot be told, and refuses.
pub trait Disk {
    /// The plain full path `path` leads to, with links and junctions followed.
    fn resolve(&self, path: &Path) -> Option<PathBuf>;
    /// Whether the resolved `path` is on a disk fixed in this computer.
    fn on_fixed_drive(&self, path: &Path) -> bool;
    /// The program folders of Windows, resolved, as the system tells them.
    fn program_folders(&self) -> Vec<PathBuf>;
    /// The paths of what `folder` holds. More than [`super::MAX_ENTRIES`] of them need
    /// not be all given, as long as more than that many are.
    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>>;
    /// The attributes and the permissions of `path` itself, not of what it links to.
    fn read(&self, path: &Path) -> Option<Element>;
    /// Whether there is nothing at `path`: not found, rather than not readable.
    fn vanished(&self, _path: &Path) -> bool {
        false
    }
}

/// Whether `folder` is below `root`, part by part and whatever the case. Only the ASCII
/// letters are folded: what differs otherwise is refused.
fn strictly_inside(folder: &Path, root: &Path) -> bool {
    let same = |a: Component, b: Component| a.as_os_str().eq_ignore_ascii_case(b.as_os_str());
    let mut parts = folder.components();
    let begins = root
        .components()
        .all(|wanted| parts.next().is_some_and(|part| same(part, wanted)));
    root.has_root() && begins && parts.next().is_some()
}

/// The resolved path of `program`, if it may be started with the rights of an
/// administrator unasked: it is in a folder of its own under a program folder of a fixed
/// disk, its path holds no `%`, and only administrators and the system can change it,
/// what its folder holds, and the folders that lead to it.
pub fn judge_program(program: &Path, disk: &impl Disk) -> Result<PathBuf, PlatformError> {
    let unprotected = |path: &Path| PlatformError::UnprotectedProgram(path.to_path_buf());
    let resolved = disk.resolve(program).ok_or_else(|| unprotected(program))?;
    if !disk.on_fixed_drive(&resolved) {
        return Err(unprotected(&resolved));
    }
    let folders = disk.program_folders();
    let installed = |folder: &&Path| folders.iter().any(|root| strictly_inside(folder, root));
    let folder = resolved.parent().filter(installed);
    let folder = folder.ok_or_else(|| PlatformError::OutsideProgramFiles(resolved.clone()))?;
    // The task scheduler replaces `%NAME%` with a variable, which the user can set.
    if resolved.to_string_lossy().contains('%') {
        return Err(PlatformError::PercentInPath(resolved));
    }
    let security = |path: &Path| disk.read(path).map(|element| element.security);
    if let Some(path) = first_unprotected(&resolved, security) {
        return Err(unprotected(&path));
    }
    tree::check_inside(folder, disk, &tree::RUN).map_err(|fault| match fault {
        tree::Fault::Unprotected(path) => PlatformError::UnprotectedProgram(path),
        tree::Fault::Crowded => PlatformError::CrowdedProgramFolder(folder.to_path_buf()),
    })?;
    Ok(resolved)
}
