//! The variables of the new environment, each set as soon as it is known: the system
//! expands `%SystemDrive%` or `%USERPROFILE%` of this process when asked for a folder.

use std::ffi::OsString;
use std::path::PathBuf;

use super::{ACTION, Block, Folder, Machine, refused};
use crate::PlatformError;
use crate::error::system;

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

/// The same for the user: the folder of the user first, as the others are under it.
const OF_THE_USER: [(Folder, &[&str]); 3] = [
    (Folder::Profile, &["USERPROFILE"]),
    (Folder::RoamingAppData, &["APPDATA"]),
    (Folder::LocalAppData, &["LOCALAPPDATA"]),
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

fn told(machine: &impl Machine, folder: Folder) -> Result<PathBuf, PlatformError> {
    let path = machine.folder(folder);
    let path = path.filter(|path| !path.as_os_str().is_empty());
    path.ok_or_else(|| refused(format!("Windows does not tell the folder {folder:?}")))
}

/// What comes from the two folders of Windows, and the facts of the computer.
fn of_windows(
    writer: &mut Writer<'_, impl Block>,
    machine: &impl Machine,
) -> Result<(), PlatformError> {
    let windows = told(machine, Folder::Windows)?;
    let system32 = told(machine, Folder::System)?;
    let drive: String = windows.to_string_lossy().chars().take(2).collect();
    if !drive.ends_with(':') {
        return Err(refused("the folder of Windows is on no drive".to_owned()));
    }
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

fn of_folders(
    writer: &mut Writer<'_, impl Block>,
    machine: &impl Machine,
    folders: &[(Folder, &[&'static str])],
) -> Result<(), PlatformError> {
    for (folder, names) in folders {
        let path = told(machine, *folder)?;
        for name in *names {
            writer.put(name, &path)?;
        }
    }
    Ok(())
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
    of_folders(&mut writer, machine, &OF_THE_MACHINE)?;
    of_folders(&mut writer, machine, &OF_THE_USER)?;
    let temp = told(machine, Folder::LocalAppData)?.join("Temp");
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
