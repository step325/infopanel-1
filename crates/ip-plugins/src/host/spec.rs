//! What is run for one plugin folder.

use std::collections::hash_map::RandomState;
use std::ffi::{OsStr, OsString};
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use ip_sensors::libre::DOTNET_FOLDER;

/// The plugin host built by `dotnet/InfoPanel.Plugins.Host.Rs`.
pub const HOST_FILE_NAME: &str = "InfoPanel.Plugins.Host.exe";

/// The folder of the host inside [`DOTNET_FOLDER`].
const HOST_FOLDER: &str = "host";

/// The environment variable that gives the shipped host the folder it writes in, in the
/// place of `%LOCALAPPDATA%` (`dotnet/InfoPanel.Plugins.Host.Rs/HostEnvironment.cs`).
pub const HOST_DATA_VARIABLE: &str = "INFOPANEL_RS_DATA";

/// Where the shipped host keeps `{plugin id}.config.json` for `data_folder`: the sources of
/// the original add these two folders to the one they are given. Settings copied from the
/// original program belong here.
pub fn host_settings_folder(data_folder: &Path) -> PathBuf {
    data_folder.join("InfoPanel").join("plugins")
}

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
    /// Where the shipped host writes; other hosts decide for themselves.
    data_folder: Option<PathBuf>,
    working_folder: Option<PathBuf>,
}

impl HostProgram {
    /// `InfoPanel.Plugins.Host.exe`, which takes only the pipe and the DLL.
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            leading: Vec::new(),
            data_folder: None,
            working_folder: None,
        }
    }

    /// The host shipped with the program installed in `app_folder`. It writes the settings
    /// and the logs of the plugins under `data_folder`, a folder of this program (that of
    /// the hosts, protected where it is elevated): never in the one of the original.
    ///
    /// A relative folder is resolved from the current one: the host ignores a data folder
    /// that is not fully qualified. An empty one is an error.
    ///
    /// The host starts in `app_folder`, which the original makes its current one
    /// (`App.xaml.cs:310-315`): a plugin may name a file from there.
    pub fn beside(app_folder: &Path, data_folder: impl Into<PathBuf>) -> io::Result<Self> {
        let app = std::path::absolute(app_folder)?;
        let folder = app.join(DOTNET_FOLDER).join(HOST_FOLDER);
        let program = Self {
            data_folder: Some(std::path::absolute(data_folder.into())?),
            ..Self::new(folder.join(HOST_FILE_NAME))
        };
        Ok(program.in_folder(app))
    }

    /// The `InfoPanel.exe` of an installation of the original, the emergency way: its host
    /// is chosen by a first argument. It writes in the data folder of the original.
    pub fn installed_app(program: impl Into<PathBuf>) -> Self {
        Self::new(program).arg("--plugin-host")
    }

    /// Starts the host with `folder` as its current one.
    #[must_use]
    pub fn in_folder(mut self, folder: impl Into<PathBuf>) -> Self {
        self.working_folder = Some(folder.into());
        self
    }

    /// The current folder the host starts with; that of this program when `None`.
    pub fn working_folder(&self) -> Option<&Path> {
        self.working_folder.as_deref()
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

    /// The variables to add to the environment of the process.
    pub fn environment(&self) -> impl Iterator<Item = (&'static str, &OsStr)> {
        let folder = self.data_folder.iter();
        folder.map(|folder| (HOST_DATA_VARIABLE, folder.as_os_str()))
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
