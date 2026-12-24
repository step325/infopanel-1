//! One plugin folder.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{BUNDLED_FOLDER, Problem};
use crate::{HostSpec, PluginInfo};

/// The file that says a plugin came from the catalogue.
const HUB_FILE: &str = ".hub";

/// Where a package comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Shipped with the program: it cannot be removed.
    Bundled,
    /// Added by the user.
    External,
}

/// A plugin folder and what it says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginPackage {
    /// Name of the folder, which names the DLL too.
    pub folder_name: String,
    /// The folder.
    pub folder: PathBuf,
    /// The DLL to give to the host.
    pub dll_path: PathBuf,
    /// The line that stands for this plugin in `plugins.bin`: relative for a bundled one.
    pub state_key: String,
    /// Where it comes from.
    pub origin: Origin,
    /// `PluginInfo.ini`, when there is one.
    pub info: Option<PluginInfo>,
    /// What `.hub` holds, when the plugin came from the catalogue.
    pub hub: Option<String>,
}

impl PluginPackage {
    pub(super) fn read(
        folder_name: String,
        folder: PathBuf,
        origin: Origin,
        problems: &mut Vec<Problem>,
    ) -> Self {
        let dll_name = format!("{folder_name}.dll");
        let saved_folder = match origin {
            Origin::Bundled => Path::new(BUNDLED_FOLDER).join(&folder_name),
            Origin::External => folder.clone(),
        };
        let info = optional(folder.join("PluginInfo.ini"), problems);
        let hub = optional(folder.join(HUB_FILE), problems);
        Self {
            state_key: saved_folder.join(&dll_name).to_string_lossy().into_owned(),
            dll_path: dll_in(&folder, &dll_name),
            info: info.map(|bytes| PluginInfo::parse(&bytes)),
            hub: hub
                .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_owned())
                .filter(|text| !text.is_empty()),
            folder_name,
            folder,
            origin,
        }
    }

    /// The name of its manifest, or else of its folder.
    pub fn display_name(&self) -> &str {
        let written = self.info.as_ref().and_then(|info| info.name.as_deref());
        written.unwrap_or(&self.folder_name)
    }

    /// What the host manager runs for it.
    pub fn host_spec(&self) -> HostSpec {
        HostSpec::new(&self.dll_path, &self.state_key)
    }
}

/// The bytes of a file that may not be there; another failure is noted.
fn optional(path: PathBuf, problems: &mut Vec<Problem>) -> Option<Vec<u8>> {
    match fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            if error.kind() != ErrorKind::NotFound {
                problems.push(Problem { path, error });
            }
            None
        }
    }
}

/// The DLL named after the folder, whatever case it is written in: Windows does not care,
/// and one plugin of the catalogue relies on it.
fn dll_in(folder: &Path, dll_name: &str) -> PathBuf {
    let exact = folder.join(dll_name);
    if exact.is_file() {
        return exact;
    }
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut files = entries.map(|entry| entry.path());
    let other_case = files.find(|path| {
        let name = path.file_name().and_then(|name| name.to_str());
        name.is_some_and(|name| name.eq_ignore_ascii_case(dll_name))
    });
    other_case.unwrap_or(exact)
}

/// Writes `.hub`, which the original reads back trimmed (`PluginMonitor.cs:347-350`).
pub fn write_hub(folder: &Path, text: &str) -> io::Result<()> {
    fs::write(folder.join(HUB_FILE), text)
}
