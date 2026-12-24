//! The folder shared by all users, `<ProgramData>\infopanel-rs`, where any user may make
//! folders: it is trusted only if this program made it. One that a program without rights
//! prepared can look exactly as ours, with an owner and permissions it kept from somewhere
//! else, so what tells them apart is a mark that only administrators write, holding the
//! identity that the file system gave the folder we made.

use std::io;
use std::path::{Path, PathBuf};

use crate::PlatformError;
use crate::error::system;

/// The names tried for a folder set aside.
const ASIDE: u32 = 1000;

/// What the trust in the shared folder asks of the system.
pub trait SharedSystem {
    /// What holds the lock of [`SharedSystem::lock`] until dropped.
    type Held;
    /// Keeps every other program that settles the folder waiting. An error if it cannot
    /// be had, and then nothing is looked at nor changed.
    fn lock(&self) -> io::Result<Self::Held>;
    /// The identity of what is at `path`, a link not followed; `None` if nothing is.
    fn identity(&self, path: &Path) -> io::Result<Option<String>>;
    /// Creates the folder with its permissions from the start; `false` if something was
    /// already there, which is then not of our making.
    fn create_new(&self, path: &Path) -> io::Result<bool>;
    /// Renames what is at `from`, a link not followed.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// The identity marked as that of the folder we made.
    fn mark(&self) -> io::Result<Option<String>>;
    /// Marks `identity`, where only administrators write.
    fn set_mark(&self, identity: &str) -> io::Result<()>;
}

/// What is to be done with the shared folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Ours,
    SetAside,
    Create,
}

fn verdict(present: Option<&str>, mark: Option<&str>) -> Verdict {
    match present {
        None => Verdict::Create,
        Some(identity) if mark == Some(identity) => Verdict::Ours,
        Some(_) => Verdict::SetAside,
    }
}

fn read(shared: &Path, system_of: &impl SharedSystem) -> Result<Verdict, PlatformError> {
    let failed = || system("check the shared folder");
    let present = system_of.identity(shared).map_err(failed())?;
    let mark = system_of.mark().map_err(failed())?;
    Ok(verdict(present.as_deref(), mark.as_deref()))
}

fn foreign(shared: &Path) -> impl FnOnce(io::Error) -> PlatformError {
    let path = shared.to_path_buf();
    move |source| PlatformError::ForeignShared { path, source }
}

/// Renames `shared` to the first free `<name>.set-aside-<n>` beside it.
fn set_aside(shared: &Path, system_of: &impl SharedSystem) -> io::Result<PathBuf> {
    for number in 1..=ASIDE {
        let mut name = shared.as_os_str().to_owned();
        name.push(format!(".set-aside-{number}"));
        let to = PathBuf::from(name);
        if system_of.identity(&to)?.is_none() {
            system_of.rename(shared, &to)?;
            return Ok(to);
        }
    }
    Err(io::Error::other("there are too many folders set aside"))
}

/// Creates `shared` and marks it as ours.
fn make(shared: &Path, system_of: &impl SharedSystem) -> io::Result<()> {
    if !system_of.create_new(shared)? {
        return Err(io::Error::other("another program made it meanwhile"));
    }
    let identity = system_of.identity(shared)?;
    let identity = identity.ok_or_else(|| io::Error::other("it is gone"))?;
    system_of.set_mark(&identity)
}

/// Makes `shared` a folder of our making, to be done before anything in it is used. One
/// that is there and is not ours is set aside, and its new path given to be told. A folder
/// is made or set aside under one lock: two programs at their first start would otherwise
/// set aside what the other had made and not yet marked. The one already marked as ours is
/// known without it, since its name can be taken first by a program without rights.
pub fn settle_shared(
    shared: &Path,
    system_of: &impl SharedSystem,
) -> Result<Option<PathBuf>, PlatformError> {
    // A look that fails is made again under the lock, and reported from there.
    if let Ok(Verdict::Ours) = read(shared, system_of) {
        return Ok(None);
    }
    let _held = system_of.lock().map_err(foreign(shared))?;
    let aside = match read(shared, system_of)? {
        Verdict::Ours => return Ok(None),
        Verdict::Create => None,
        Verdict::SetAside => Some(set_aside(shared, system_of).map_err(foreign(shared))?),
    };
    make(shared, system_of).map_err(foreign(shared))?;
    Ok(aside)
}

/// Whether `shared` is there and of our making; nothing is changed.
pub fn check_ours(shared: &Path, system_of: &impl SharedSystem) -> Result<(), PlatformError> {
    match read(shared, system_of)? {
        Verdict::Ours => Ok(()),
        Verdict::SetAside | Verdict::Create => {
            let why = io::Error::other("it is not the one that was marked");
            Err(foreign(shared)(why))
        }
    }
}

/// [`settle_shared`] on this computer, whose mark is in the registry of the machine. It
/// asks for an elevated process.
pub fn settle_shared_folder(shared: &Path) -> Result<Option<PathBuf>, PlatformError> {
    #[cfg(windows)]
    {
        settle_shared(shared, &super::windows::Marked::MACHINE)
    }
    #[cfg(not(windows))]
    {
        let _ = shared;
        Err(PlatformError::Unsupported("making the shared folder"))
    }
}
