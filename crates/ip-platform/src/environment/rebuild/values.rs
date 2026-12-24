//! The variables of the new environment, each set as soon as it is known: the system
//! expands `%SystemDrive%` or `%USERPROFILE%` of this process when asked for a folder.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{ACTION, Block, Folder, Machine, refused};
use crate::error::system;
use crate::{PlatformError, local_path};

/// `PATHEXT` of a new installation of Windows.
const PATHEXT: &str = ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC";

/// The folders of the machine and the variables each gives, asked in this order.
const OF_THE_MACHINE: [(Folder, &[&str]); 6] = [
    (Folder::ProgramData, &["ProgramData", "ALLUSERSPROFILE"]),
    (Folder::Public, &["PUBLIC"]),
    (Folder::ProgramFiles, &["ProgramFiles"]),
    (Folder::ProgramFilesX86, &["ProgramFiles(x86)"]),
    (Folder::ProgramFilesX64, &["ProgramW6432"]),
    (Folder::CommonProgramFiles, &["CommonProgramFiles"]),
];

struct Writer<'a, B> {
    block: &'a mut B,
    written: Vec<(&'static str, OsString)>,
}

impl<B: Block> Writer<'_, B> {
    fn put(&mut self, name: &'static str, value: impl Into<OsString>) -> Result<(), PlatformError> {
        let value = value.into();
        self.block.set(name, &value).map_err(system(ACTION))?;
        self.written.push((name, value));
        Ok(())
    }
}

/// A folder as the system tells it, whatever it says.
fn asked(machine: &impl Machine, folder: Folder) -> Result<PathBuf, PlatformError> {
    let path = machine.folder(folder);
    path.ok_or_else(|| refused(format!("Windows does not tell the folder {folder:?}")))
}

/// Whether a folder is the full path of a drive and means what it says: not a relative
/// path, another computer, a `%NAME%` left to expand, a `.` or a `..`.
fn usable(path: &Path) -> bool {
    let whole = |text: &str| local_path(text).is_some_and(|local| local == path);
    let plain = |text: &str| !text.contains('%') && whole(text);
    path.to_str().is_some_and(plain)
}

/// A folder as the system tells it, if it is [`usable`]. Those of the user come from
/// `HKCU`, which a program without rights writes.
fn told(machine: &impl Machine, folder: Folder) -> Result<PathBuf, PlatformError> {
    let path = asked(machine, folder)?;
    if usable(&path) {
        return Ok(path);
    }
    Err(refused(format!(
        "the folder {folder:?} is not the full path of a disk of this computer: {path:?}"
    )))
}

/// What comes from the two folders of Windows, and the facts of the computer.
fn of_windows(
    writer: &mut Writer<'_, impl Block>,
    machine: &impl Machine,
) -> Result<(), PlatformError> {
    let windows = told(machine, Folder::Windows)?;
    let system32 = told(machine, Folder::System)?;
    // The letter and the colon: what `told` gives begins with them.
    let drive: String = windows.to_string_lossy().chars().take(2).collect();
    writer.put("SystemRoot", &windows)?;
    writer.put("windir", &windows)?;
    writer.put("SystemDrive", drive)?;
    writer.put("ComSpec", system32.join("cmd.exe"))?;
    let mut path = system32.clone().into_os_string();
    for folder in [windows, system32.join("Wbem")] {
        path.push(";");
        path.push(folder);
    }
    writer.put("PATH", path)?;
    writer.put("PATHEXT", PATHEXT)?;
    writer.put("OS", "Windows_NT")?;
    writer.put("NUMBER_OF_PROCESSORS", machine.processors().to_string())?;
    match machine.architecture() {
        Some(architecture) => writer.put("PROCESSOR_ARCHITECTURE", architecture),
        None => Ok(()),
    }
}

fn of_machine(
    writer: &mut Writer<'_, impl Block>,
    machine: &impl Machine,
) -> Result<(), PlatformError> {
    for (folder, names) in &OF_THE_MACHINE {
        let path = told(machine, *folder)?;
        for name in *names {
            writer.put(name, &path)?;
        }
    }
    Ok(())
}

/// The folders of the user, and gives the local data. The folder of the user comes first,
/// as the others are under it.
///
/// Windows lets the roaming data live on another computer (folder redirection), and this
/// program writes nothing there: instead of stopping the program, a place that is not
/// [`usable`] gives way to the usual one under the folder of the user.
fn of_user(
    writer: &mut Writer<'_, impl Block>,
    machine: &impl Machine,
) -> Result<PathBuf, PlatformError> {
    let profile = told(machine, Folder::Profile)?;
    writer.put("USERPROFILE", &profile)?;
    let roaming = asked(machine, Folder::RoamingAppData)?;
    let roaming = Some(roaming).filter(|path| usable(path));
    let usual = || profile.join("AppData").join("Roaming");
    writer.put("APPDATA", roaming.unwrap_or_else(usual))?;
    let local = told(machine, Folder::LocalAppData)?;
    writer.put("LOCALAPPDATA", &local)?;
    Ok(local)
}

/// Sets every variable of the new environment and gives them back.
pub(super) fn write(
    block: &mut impl Block,
    machine: &impl Machine,
) -> Result<Vec<(&'static str, OsString)>, PlatformError> {
    let mut writer = Writer {
        block,
        written: Vec::new(),
    };
    of_windows(&mut writer, machine)?;
    of_machine(&mut writer, machine)?;
    let temp = of_user(&mut writer, machine)?.join("Temp");
    writer.put("TEMP", &temp)?;
    writer.put("TMP", &temp)?;
    if let Some(user) = machine.user_name() {
        writer.put("USERNAME", user)?;
    }
    if let Some(computer) = machine.computer_name() {
        writer.put("COMPUTERNAME", computer)?;
    }
    Ok(writer.written)
}
