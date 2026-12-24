//! What the environment of the process is rebuilt with, over what the system tells
//! through [`Machine`] and the variables that [`Block`] reads and writes.
//!
//! The folders of the user are not beyond its reach: the system reads them from `HKCU`
//! (`Explorer\User Shell Folders`), so `LOCALAPPDATA`, `APPDATA`, `USERPROFILE`, `TEMP`
//! and the data folder are wherever a program without rights of that user says, as long
//! as it is the full path of a drive. No program is looked for in them. `APPDATA` alone
//! does not stop the program when it is elsewhere: see `values.rs`.

use std::ffi::{OsStr, OsString};
use std::io;
use std::path::PathBuf;

use crate::PlatformError;
use crate::error::system;

#[cfg(test)]
mod tests;
mod values;

/// The inherited variables that go into the new environment as they are: none. The
/// names this program reads, and why each stays out:
///
/// - `INFOPANEL_RS_DATA_DIR` moves the data folder. It chooses no program, but an
///   elevated process writes there, and copies the folder of the original into it at the
///   first start. `--data-dir` does the same, for whoever starts the program.
/// - `INFOPANEL_DATA_DIR` moves the folder of the Linux port: not read on Windows.
/// - `INFOPANEL_SVG_FONT` and `INFOPANEL_RS_DATA` are set by this program for its SVG
///   helper and its plugin hosts at each start, never read from what it inherited.
/// - `IP_*` are read only by the tests.
/// - `PATH`, `LOCALAPPDATA`, `USERPROFILE`, `ProgramData` and `COMPUTERNAME` are rebuilt.
const KEPT: &[&str] = &[];

/// Under Wine alone: it tells the user apart by this variable, and without it the
/// folders of the user are not found. Windows does not read it.
const KEPT_UNDER_WINE: &[&str] = &["WINEUSERNAME"];

const ACTION: &str = "rebuild the environment of the process";

/// A folder the system is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Folder {
    /// The folder of Windows.
    Windows,
    /// `System32`.
    System,
    /// Data shared by all users.
    ProgramData,
    /// The files shared by all users.
    Public,
    /// The program folder.
    ProgramFiles,
    /// The program folder of the 32 bit programs.
    ProgramFilesX86,
    /// The program folder of the 64 bit programs.
    ProgramFilesX64,
    /// The files shared between programs.
    CommonProgramFiles,
    /// The folder of the user.
    Profile,
    /// The roaming data of the user.
    RoamingAppData,
    /// The local data of the user.
    LocalAppData,
}

/// What the new environment asks of the system. `None` is what cannot be told.
pub(super) trait Machine {
    /// Whether the system is Wine rather than Windows.
    fn under_wine(&self) -> bool;
    /// A folder, as the system knows it.
    fn folder(&self, folder: Folder) -> Option<PathBuf>;
    /// The name of the user.
    fn user_name(&self) -> Option<OsString>;
    /// The name of the computer.
    fn computer_name(&self) -> Option<OsString>;
    /// How many processors there are.
    fn processors(&self) -> u32;
    /// The architecture, as `PROCESSOR_ARCHITECTURE` names it.
    fn architecture(&self) -> Option<&'static str>;
}

/// The variables of the process.
pub(super) trait Block {
    /// Every variable, in the order of the system.
    fn entries(&self) -> io::Result<Vec<(OsString, OsString)>>;
    /// Removes a variable. Whether it went is told by reading again.
    fn remove(&mut self, name: &OsStr);
    /// Sets a variable.
    fn set(&mut self, name: &str, value: &OsStr) -> io::Result<()>;
}

fn refused(why: String) -> PlatformError {
    system(ACTION)(io::Error::other(why))
}

/// The first variable that is not as it has to be: an inherited name that holds something
/// else than what was written, or something written that is not there.
fn wrong(
    kept: impl Fn(&OsStr) -> bool,
    inherited: &[(OsString, OsString)],
    now: &[(OsString, OsString)],
    written: &[(&str, OsString)],
) -> Option<OsString> {
    let ours = |name: &OsStr, value: &OsStr| {
        let same = |(n, v): &(&str, OsString)| name.eq_ignore_ascii_case(n) && value == v;
        written.iter().any(same)
    };
    let was_inherited = |name: &OsStr| {
        let same = |(n, _): &(OsString, OsString)| name.eq_ignore_ascii_case(n);
        inherited.iter().any(same)
    };
    let stays = now
        .iter()
        .find(|(n, v)| was_inherited(n) && !kept(n) && !ours(n, v));
    let missing = written.iter().find(|(name, value)| {
        let there = |(n, v): &(OsString, OsString)| n.eq_ignore_ascii_case(name) && v == value;
        !now.iter().any(there)
    });
    let stays = stays.map(|(name, _)| name.clone());
    stays.or_else(|| missing.map(|(name, _)| OsString::from(name)))
}

/// Removes every inherited variable and sets those rebuilt from the system. It reads the
/// variables again at the end: what is not as wanted is an error.
pub(super) fn replace(block: &mut impl Block, machine: &impl Machine) -> Result<(), PlatformError> {
    let staying = if machine.under_wine() {
        KEPT_UNDER_WINE
    } else {
        KEPT
    };
    let kept = |name: &OsStr| staying.iter().any(|kept| name.eq_ignore_ascii_case(kept));
    let inherited = block.entries().map_err(system(ACTION))?;
    for (name, _) in inherited.iter().filter(|(name, _)| !kept(name)) {
        block.remove(name);
    }
    let written = values::write(block, machine)?;
    let now = block.entries().map_err(system(ACTION))?;
    match wrong(kept, &inherited, &now, &written) {
        Some(name) => Err(refused(format!("the variable {name:?} is not as rebuilt"))),
        None => Ok(()),
    }
}
