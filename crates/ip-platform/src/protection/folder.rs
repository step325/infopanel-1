//! The folder of the added plugins: the program runs their code with the rights of an
//! administrator. It is judged as the folder of the program, wherever it is.

use std::io;
use std::path::Path;

use ip_paths::is_remote_or_device;

use super::tree::{self, DEVICE, DIRECTORY, Fault, REPARSE_POINT};
use super::{Disk, ON_FOLDER, first_held};
use crate::PlatformError;
use crate::error::system;

/// What [`ensure_protected_folder`] creates a folder with: the owner and the group are
/// the administrators; nothing is inherited from above (`P`); administrators and the
/// system have full control, the users read and execute, here and in what is inside.
#[cfg(windows)]
pub(super) const FOLDER_SDDL: &str =
    "O:BAG:BAD:P(A;OICI;FA;;;BA)(A;OICI;FA;;;SY)(A;OICI;0x1200a9;;;BU)";

pub(super) fn unprotected(path: &Path) -> PlatformError {
    PlatformError::UnprotectedPlugins(path.to_path_buf())
}

/// Whether the text of `folder` can only mean one folder of this computer: from a root,
/// no server or device, no `.` or `..`, no name ending with a dot or a space.
pub(super) fn plain(folder: &Path) -> bool {
    let text = folder.to_string_lossy();
    let mut names = text.split(['/', '\\']);
    folder.has_root()
        && !is_remote_or_device(&text)
        && !names.any(|name| name.ends_with(['.', ' ']))
}

/// `folder` and each folder above, up to the root of the disk: a folder, not a link, that
/// only administrators can take away or, for `folder` itself, change.
pub(super) fn check_way(folder: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    let security = |path: &Path| {
        let element = disk.read(path)?;
        let kind = element.attributes & (DIRECTORY | REPARSE_POINT | DEVICE);
        (kind == DIRECTORY).then_some(element.security)
    };
    match first_held(folder, &[ON_FOLDER], security) {
        Some(path) => Err(unprotected(&path)),
        None => Ok(()),
    }
}

/// [`check_protected_tree`] over what `disk` tells.
pub fn judge_tree(folder: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    judge_folder(folder, disk)?;
    tree::check_inside(folder, disk, &tree::RUN).map_err(|fault| match fault {
        Fault::Unprotected(path) => PlatformError::UnprotectedPlugins(path),
        Fault::Crowded => PlatformError::CrowdedPluginFolder(folder.to_path_buf()),
    })
}

/// [`check_protected_folder`] over what `disk` tells.
pub fn judge_folder(folder: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    if !plain(folder) || !disk.on_fixed_drive(folder) {
        return Err(unprotected(folder));
    }
    check_way(folder, disk)?;
    // A letter given to another folder, or any other way to somewhere else.
    let same = |resolved: std::path::PathBuf| {
        resolved
            .as_os_str()
            .eq_ignore_ascii_case(folder.as_os_str())
    };
    if !disk.resolve(folder).is_some_and(same) {
        return Err(unprotected(folder));
    }
    Ok(())
}

/// [`ensure_protected_folder`] over what `disk` tells; `create` makes one folder with its
/// permissions and leaves alone one that is there.
pub fn ensure_judged(
    folder: &Path,
    disk: &impl Disk,
    create: impl Fn(&Path) -> io::Result<()>,
) -> Result<(), PlatformError> {
    let above = |parent: &&Path| plain(folder) && parent.parent().is_some();
    let parent = folder.parent().filter(above);
    let parent = parent.ok_or_else(|| unprotected(folder))?;
    let made = |path: &Path| create(path).map_err(system("create the folder of the plugins"));
    made(parent)?;
    // Nothing is created inside a folder of others, or through a link.
    check_way(parent, disk)?;
    made(folder)?;
    judge_tree(folder, disk)
}

/// Whether the added plugins in `folder` may be run with the rights of an administrator:
/// on a fixed disk, only administrators and the system can change `folder`, every file
/// and folder inside it, and take away what leads to it; no link, junction or other
/// reparse point inside or on the way. The error names the first element that does not
/// pass. It walks the whole folder.
///
/// To be called before the host of each added plugin is started: a plugin that does not
/// pass is not started, and the user reads why.
pub fn check_protected_tree(folder: &Path) -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        judge_tree(folder, &super::windows::System)
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        Err(PlatformError::Unsupported("judging permissions"))
    }
}

/// Whether only administrators and the system can change `folder` itself and take away
/// what leads to it, whatever is inside: enough to remove something from it, not to run
/// or to read what it holds.
pub fn check_protected_folder(folder: &Path) -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        judge_folder(folder, &super::windows::System)
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        Err(PlatformError::Unsupported("judging permissions"))
    }
}

/// Creates `folder` in the shared folder, with permissions of its own: only
/// administrators and the system write there. The shared folder must be the one
/// [`super::settle_shared_folder`] made. A folder that exists keeps its permissions and
/// is judged: the result is that of [`check_protected_tree`], and nothing is created
/// inside a folder that does not pass. It asks for an elevated process.
pub fn ensure_protected_folder(folder: &Path) -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        let shared = folder.parent().ok_or_else(|| unprotected(folder))?;
        super::shared::check_ours(shared, &super::windows::Marked::MACHINE)?;
        let create = |path: &Path| super::windows::create(path, FOLDER_SDDL);
        ensure_judged(folder, &super::windows::System, create)
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        Err(PlatformError::Unsupported("creating a protected folder"))
    }
}
