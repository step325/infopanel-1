//! What is run for one plugin folder.

use std::collections::hash_map::RandomState;
use std::ffi::OsString;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ip_sensors::libre::DOTNET_FOLDER;

/// The plugin host built by `dotnet/InfoPanel.Plugins.Host.Rs`.
pub const HOST_FILE_NAME: &str = "InfoPanel.Plugins.Host.exe";

/// The folder of the host inside [`DOTNET_FOLDER`].
const HOST_FOLDER: &str = "host";

/// One plugin folder to run, in a host process of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostSpec {
    /// The DLL given to the host; absolute, so that the working folder does not matter.
    pub dll_path: PathBuf,
    /// The text that stands for this plugin in `plugins.bin`, which for the bundled ones is
    /// a relative path. It is also what the manager knows the host by.
    pub state_key: String,
}

impl HostSpec {
    /// A plugin folder.
    pub fn new(dll_path: impl Into<PathBuf>, state_key: impl Into<String>) -> Self {
        Self {
            dll_path: dll_path.into(),
            state_key: state_key.into(),
        }
    }
}

/// The executable that hosts the plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostProgram {
    program: PathBuf,
    leading: Vec<OsString>,
}

impl HostProgram {
    /// `InfoPanel.Plugins.Host.exe`, which takes only the pipe and the DLL.
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            leading: Vec::new(),
        }
    }

    /// The host shipped with the program installed in `app_folder`.
    pub fn beside(app_folder: &Path) -> Self {
        let folder = app_folder.join(DOTNET_FOLDER).join(HOST_FOLDER);
        Self::new(folder.join(HOST_FILE_NAME))
    }

    /// The `InfoPanel.exe` of an installation of the original, the emergency way: its host
    /// is chosen by a first argument.
    pub fn installed_app(program: impl Into<PathBuf>) -> Self {
        Self::new(program).arg("--plugin-host")
    }

    /// Adds an argument before those of the pipe and of the DLL.
    #[must_use]
    pub fn arg(mut self, argument: impl Into<OsString>) -> Self {
        self.leading.push(argument.into());
        self
    }

    /// The executable.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// The arguments, one by one: quoting them is left to the standard library.
    pub fn arguments(&self, pipe: &str, dll: &Path) -> Vec<OsString> {
        let mut arguments = self.leading.clone();
        arguments.extend(["--pipe".into(), pipe.into()]);
        arguments.extend(["--plugin".into(), dll.into()]);
        arguments
    }
}

/// A new pipe name, `InfoPanel.Plugin.` and 32 hexadecimal digits as the original makes
/// from a GUID. The digits come from the random seeds of the standard hasher; what protects
/// the pipe is its access list, not the secrecy of the name.
pub fn pipe_name() -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let digits = || {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64(SEQUENCE.fetch_add(1, Ordering::Relaxed));
        hasher.finish()
    };
    format!("InfoPanel.Plugin.{:016x}{:016x}", digits(), digits())
}
