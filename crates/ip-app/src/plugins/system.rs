//! What the plugins need of the operating system, so that the tests can put their own in
//! its place.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ip_plugins::{Fetch, HostLauncher, HttpFetch, ImageOpener, Timings};

/// Judges the folders of the added plugins and of the hosts of an elevated program,
/// whose hosts run with its rights (`PIANO.md`, the elevated program).
pub trait Guard: fmt::Debug + Send + Sync {
    /// Makes `shared`, the folder that holds the other two, one of this program: what
    /// somebody else made is set aside, and its new path given. An error keeps every
    /// host from starting.
    fn settle(&self, shared: &Path) -> Result<Option<PathBuf>, String>;
    /// Creates the folder, if it is not there, with permissions of its own, and judges it
    /// with all it holds.
    fn prepare(&self, folder: &Path) -> Result<(), String>;
    /// Creates the folder of the plugin hosts, if it is not there, so that only
    /// administrators and the system read and write it, and judges it with all it holds.
    fn private(&self, folder: &Path) -> Result<(), String>;
    /// Whether only administrators can change `folder` itself, whatever is inside.
    fn folder(&self, folder: &Path) -> Result<(), String>;
    /// Whether only administrators can change `folder` and all it holds.
    fn tree(&self, folder: &Path) -> Result<(), String>;
}

/// The judgement of this computer (`ip_platform`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Protected;

impl Guard for Protected {
    fn settle(&self, shared: &Path) -> Result<Option<PathBuf>, String> {
        ip_platform::settle_shared_folder(shared).map_err(|error| error.to_string())
    }

    fn prepare(&self, folder: &Path) -> Result<(), String> {
        ip_platform::ensure_protected_folder(folder).map_err(|error| error.to_string())
    }

    fn private(&self, folder: &Path) -> Result<(), String> {
        ip_platform::ensure_private_folder(folder).map_err(|error| error.to_string())
    }

    fn folder(&self, folder: &Path) -> Result<(), String> {
        ip_platform::check_protected_folder(folder).map_err(|error| error.to_string())
    }

    fn tree(&self, folder: &Path) -> Result<(), String> {
        ip_platform::check_protected_tree(folder).map_err(|error| error.to_string())
    }
}

/// Where the plugins meet the system.
pub trait PluginSystem: fmt::Debug + Send + Sync {
    /// What runs the hosts of the program installed in `program`; they write under
    /// `data`. The error says why there are no hosts.
    fn launcher(&self, program: &Path, data: &Path) -> Result<Arc<dyn HostLauncher>, String>;

    /// Opens the memories the plugins draw in.
    fn opener(&self) -> Box<dyn ImageOpener>;

    /// Reaches the network for the catalogue.
    fn fetch(&self) -> Arc<dyn Fetch> {
        Arc::new(HttpFetch::new())
    }

    /// Judges those folders where the program is elevated.
    fn guard(&self) -> Arc<dyn Guard> {
        Arc::new(Protected)
    }

    /// The waits of the hosts.
    fn timings(&self) -> Timings {
        Timings::default()
    }
}

/// Those of this computer: the .NET hosts beside the program on Windows, none elsewhere.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemPlugins;

#[cfg(windows)]
impl PluginSystem for SystemPlugins {
    fn launcher(&self, program: &Path, data: &Path) -> Result<Arc<dyn HostLauncher>, String> {
        let failed = |error: std::io::Error| error.to_string();
        let host = ip_plugins::HostProgram::beside(program, data).map_err(failed)?;
        let launcher = ip_plugins::WindowsLauncher::new(host).map_err(failed)?;
        Ok(Arc::new(launcher))
    }

    fn opener(&self) -> Box<dyn ImageOpener> {
        Box::new(ip_plugins::WindowsImageOpener)
    }
}

#[cfg(not(windows))]
impl PluginSystem for SystemPlugins {
    fn launcher(&self, _: &Path, _: &Path) -> Result<Arc<dyn HostLauncher>, String> {
        Err("Plugins need Windows for now.".to_owned())
    }

    fn opener(&self) -> Box<dyn ImageOpener> {
        Box::new(NoMemory)
    }
}

/// No shared memory is read on this system.
#[cfg(not(windows))]
struct NoMemory;

#[cfg(not(windows))]
impl ImageOpener for NoMemory {
    fn open(&self, _: &str, _: usize) -> std::io::Result<Arc<dyn ip_plugins::ImageMemory>> {
        Err(std::io::ErrorKind::Unsupported.into())
    }
}
