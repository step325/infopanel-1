//! The folder where the plugin hosts of one user write, `<shared>/hosts/<user>`: what
//! they keep there, credentials of services among it, is read and changed by
//! administrators and the system alone, unlike the folder of the added plugins.

use std::io;
use std::path::Path;

use super::folder::{check_way, judge_folder, plain, unprotected};
use super::tree::{self, DEVICE, DIRECTORY, Fault, REPARSE_POINT, Rule};
use super::{Disk, Security, trusted};
use crate::PlatformError;
use crate::error::system;

/// Administrators and the system, who alone are granted anything.
const GRANTED: [&str; 2] = ["S-1-5-32-544", "S-1-5-18"];

/// Owned by the administrators; nothing inherited from above (`P`); full control to
/// them and to the system, here and in what is inside, and nothing to anyone else.
#[cfg(windows)]
pub(super) const PRIVATE_SDDL: &str = "O:BAG:BAD:P(A;OICI;FA;;;BA)(A;OICI;FA;;;SY)";

/// What the making of a private folder asks of the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Making {
    /// Creates, if it is not there, a folder the users read.
    Shared,
    /// Creates, if it is not there, a private folder.
    Private,
    /// Gives an existing folder the permissions of a private one.
    Restrict,
}

/// Whether nobody but administrators and the system is granted anything.
pub(super) fn private(security: &Security) -> bool {
    let kept = |sid: &str| GRANTED.contains(&sid);
    let grants = security.grants.as_ref();
    trusted(&security.owner) && grants.is_some_and(|all| all.iter().all(|one| kept(&one.sid)))
}

const PRIVATE: Rule = Rule {
    allows: |security, _| private(security),
    skips_vanished: true,
};

/// What `path`, a folder and not a link, is granted.
fn security_of(path: &Path, disk: &impl Disk) -> Result<Security, PlatformError> {
    let element = disk.read(path).ok_or_else(|| unprotected(path))?;
    let kind = element.attributes & (DIRECTORY | REPARSE_POINT | DEVICE);
    let folder = (kind == DIRECTORY).then_some(element.security);
    folder.ok_or_else(|| unprotected(path))
}

fn check_private(path: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    match private(&security_of(path, disk)?) {
        true => Ok(()),
        false => Err(PlatformError::NotPrivate(path.to_path_buf())),
    }
}

/// Judges `folder`, the folder of one user, with the one above it and all it holds: on a
/// protected way, and nobody but administrators and the system granted anything. An
/// element that is gone by the time it is read is passed over.
pub fn judge_private_tree(folder: &Path, disk: &impl Disk) -> Result<(), PlatformError> {
    judge_folder(folder, disk)?;
    if let Some(above) = folder.parent() {
        check_private(above, disk)?;
    }
    check_private(folder, disk)?;
    tree::check_inside(folder, disk, &PRIVATE).map_err(|fault| match fault {
        Fault::Unprotected(path) => PlatformError::NotPrivate(path),
        Fault::Crowded => PlatformError::CrowdedPluginFolder(folder.to_path_buf()),
    })
}

/// [`ensure_private_folder`] over what `disk` tells and `make` does.
pub fn ensure_private_judged(
    folder: &Path,
    disk: &impl Disk,
    make: impl Fn(&Path, Making) -> io::Result<()>,
) -> Result<(), PlatformError> {
    let above = folder.parent();
    let shared = above.and_then(Path::parent).filter(|_| plain(folder));
    let shared = shared.filter(|path| path.parent().is_some());
    let (Some(above), Some(shared)) = (above, shared) else {
        return Err(unprotected(folder));
    };
    let done = |path: &Path, making| {
        make(path, making).map_err(system("make the folder of the plugin hosts"))
    };
    done(shared, Making::Shared)?;
    // Nothing is made or changed inside a folder of others, or through a link.
    check_way(shared, disk)?;
    for level in [above, folder] {
        done(level, Making::Private)?;
        let found = security_of(level, disk)?;
        // Only what is already of administrators or of the system is changed.
        if !private(&found) && GRANTED.contains(&found.owner.as_str()) {
            done(level, Making::Restrict)?;
        }
        check_private(level, disk)?;
    }
    judge_private_tree(folder, disk)
}

/// Creates `folder` and the one above it, in the shared folder that
/// [`super::settle_shared_folder`] made, and judges it as [`judge_private_tree`]. A
/// folder of the hosts that exists with wider permissions is restricted if its owner is
/// the administrators or the system, and refused otherwise. It asks for an elevated
/// process.
pub fn ensure_private_folder(folder: &Path) -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        use super::folder::FOLDER_SDDL;
        use super::windows::{Marked, System, create, restrict};
        let shared = folder.parent().and_then(Path::parent);
        let shared = shared.ok_or_else(|| unprotected(folder))?;
        super::shared::check_ours(shared, &Marked::MACHINE)?;
        ensure_private_judged(folder, &System, |path, making| match making {
            Making::Shared => create(path, FOLDER_SDDL),
            Making::Private => create(path, PRIVATE_SDDL),
            Making::Restrict => restrict(path, PRIVATE_SDDL),
        })
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        Err(PlatformError::Unsupported("creating a private folder"))
    }
}
