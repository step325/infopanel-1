//! Whether only administrators and the system can change what an elevated process runs:
//! the program and the folder of the added plugins. The rules are here, in
//! [`judge_program`] and in [`judge_tree`]; `windows.rs` only reads and writes the system.

use std::path::{Path, PathBuf};

use crate::PlatformError;

mod folder;
mod judge;
#[cfg(any(windows, test))]
mod listing;
mod private;
mod shared;
mod tree;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::{on_network_drive, sid_text};

pub use folder::{
    check_protected_folder, check_protected_tree, ensure_judged, ensure_protected_folder,
    judge_folder, judge_tree,
};
pub use judge::{Disk, Element, judge_program};
pub use private::{Making, ensure_private_folder, ensure_private_judged, judge_private_tree};
pub use shared::{SharedSystem, check_ours, settle_shared, settle_shared_folder};
pub use tree::MAX_ENTRIES;

/// An entry of a permission list that grants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    /// Who is granted, as `S-1-...`.
    pub sid: String,
    /// What is granted: the access mask of Windows.
    pub mask: u32,
    /// Only for what is created inside, not for the object itself.
    pub inherit_only: bool,
}

/// Who owns a file or a folder and who is granted what on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Security {
    /// The owner, as `S-1-...`.
    pub owner: String,
    /// The granting entries; `None` with no permission list, which grants everything.
    pub grants: Option<Vec<Grant>>,
}

/// Administrators, the system and the installer of Windows.
const TRUSTED: [&str; 3] = [
    "S-1-5-32-544",
    "S-1-5-18",
    "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464",
];

const ADD_FILE: u32 = 0x2;
const ADD_FOLDER: u32 = 0x4;
const WRITE_EA: u32 = 0x10;
const DELETE_CHILD: u32 = 0x40;
const WRITE_ATTRIBUTES: u32 = 0x100;
const DELETE: u32 = 0x1_0000;
const WRITE_DAC: u32 = 0x4_0000;
const WRITE_OWNER: u32 = 0x8_0000;
const GENERIC_ALL: u32 = 0x1000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;

/// What lets one take over an object, whatever it is.
const TAKE: u32 = WRITE_DAC | WRITE_OWNER | GENERIC_ALL;
/// What changes a file or a folder itself. `WRITE_ATTRIBUTES` alone is enough to set a
/// reparse point, which makes an empty folder a junction to anywhere (MS-FSA,
/// `FSCTL_SET_REPARSE_POINT`).
const CHANGE: u32 = TAKE | ADD_FILE | ADD_FOLDER | WRITE_ATTRIBUTES | DELETE | GENERIC_WRITE;
/// On the executable and every file: writing it or removing it. On a file `ADD_FILE` and
/// `ADD_FOLDER` are the rights to write and to append.
const ON_PROGRAM: u32 = CHANGE | WRITE_EA;
/// On its folder, where Windows looks for libraries too.
const ON_FOLDER: u32 = CHANGE | DELETE_CHILD;
/// On the folders above: moving away what leads to the program. Creating beside is
/// allowed, as Windows does at the root of the disk, and so are the attributes: these
/// folders are never empty.
const ON_ABOVE: u32 = TAKE | DELETE_CHILD | DELETE;
/// The root of a disk cannot be renamed.
const ON_ROOT: u32 = TAKE | DELETE_CHILD;

fn trusted(sid: &str) -> bool {
    TRUSTED.contains(&sid)
}

fn holds(security: &Security, forbidden: u32) -> bool {
    let refused =
        |grant: &Grant| !grant.inherit_only && !trusted(&grant.sid) && grant.mask & forbidden != 0;
    trusted(&security.owner)
        && (security.grants.as_ref()).is_some_and(|grants| !grants.iter().any(refused))
}

/// The first of `program`, its folder and the folders above, up to the root of the disk,
/// that others than administrators and the system could change. `read` gives `None` for
/// what cannot be read, which counts as unprotected. `program` must be resolved.
pub fn first_unprotected(
    program: &Path,
    read: impl Fn(&Path) -> Option<Security>,
) -> Option<PathBuf> {
    first_held(program, &[ON_PROGRAM, ON_FOLDER], read)
}

/// The same from `path` upwards: `lowest` is what is refused on the first levels, the
/// ones above them may be added to.
fn first_held(
    path: &Path,
    lowest: &[u32],
    read: impl Fn(&Path) -> Option<Security>,
) -> Option<PathBuf> {
    let chain: Vec<&Path> = path.ancestors().collect();
    if chain.len() < 2 {
        return Some(path.to_path_buf());
    }
    let root = chain.len() - 1;
    let unprotected = |&(depth, path): &(usize, &&Path)| {
        let above = if depth == root { ON_ROOT } else { ON_ABOVE };
        let forbidden = lowest.get(depth).copied().unwrap_or(above);
        !read(path).is_some_and(|security| holds(&security, forbidden))
    };
    let found = chain.iter().enumerate().find(unprotected);
    found.map(|(_, path)| path.to_path_buf())
}

/// The plain form of a resolved path of a drive of this computer: without the prefix
/// `\\?\`, and `None` for a server, a device or a volume without a letter. A name ending
/// with a dot or a space is refused too: without the prefix it would read as another one.
pub fn local_path(resolved: &str) -> Option<PathBuf> {
    let plain = resolved.strip_prefix(r"\\?\").unwrap_or(resolved);
    let mut letters = plain.chars();
    let drive = letters.next()?.is_ascii_alphabetic() && letters.as_str().starts_with(r":\");
    // Windows takes `/` as it takes `\`: a `..` between them is a `..`.
    let odd = plain
        .split(['\\', '/'])
        .any(|name| name.ends_with(['.', ' ']));
    (drive && !odd).then(|| PathBuf::from(plain))
}

/// The owner and the granting entries of a file or a folder, as Windows has them.
pub fn read_security(path: &Path) -> Result<Security, PlatformError> {
    #[cfg(windows)]
    {
        windows::read(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(PlatformError::Unsupported("reading permissions"))
    }
}

/// The resolved path of `program`, if it may be started with the rights of an
/// administrator unasked: [`judge_program`] on the disks of this computer. Otherwise the
/// error names what did not pass. It walks the whole folder of the program.
pub fn check_protected(program: &Path) -> Result<PathBuf, PlatformError> {
    #[cfg(windows)]
    {
        judge_program(program, &windows::System)
    }
    #[cfg(not(windows))]
    {
        let _ = program;
        Err(PlatformError::Unsupported("judging permissions"))
    }
}
