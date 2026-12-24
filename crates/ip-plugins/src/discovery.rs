//! Which plugin folders there are (`PluginMonitor.cs:302-350`). One broken folder loses
//! its own data only: in the original it ends the search, and with it every plugin.

mod package;

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub use package::{Origin, PluginPackage, write_hub};

/// The folder of the program that holds the plugins shipped with it.
pub const BUNDLED_FOLDER: &str = "plugins";

/// The only packages taken from the folder of the program.
pub const BUNDLED_PLUGINS: [&str; 2] = ["InfoPanel.Extras", "InfoPanel.StopWatch"];

/// The two folders that hold plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginFolders {
    /// `plugins` beside the executable.
    pub bundled: PathBuf,
    /// The folder of the added plugins, `%ProgramData%\InfoPanel\plugins` in the original.
    pub external: PathBuf,
}

impl PluginFolders {
    /// The folders of the program installed in `app_folder`; the added plugins are in
    /// `external`.
    pub fn beside(app_folder: &Path, external: impl Into<PathBuf>) -> Self {
        Self {
            bundled: app_folder.join(BUNDLED_FOLDER),
            external: external.into(),
        }
    }
}

/// Something that could not be read.
#[derive(Debug)]
pub struct Problem {
    /// The file or folder.
    pub path: PathBuf,
    /// Why.
    pub error: io::Error,
}

/// What a search found.
#[derive(Debug, Default)]
pub struct Discovery {
    /// The bundled packages first, then the added ones, each group sorted by folder name.
    pub packages: Vec<PluginPackage>,
    /// What could not be read, to be told to the user.
    pub problems: Vec<Problem>,
}

/// Searches both folders; one that is not there holds no plugin.
pub fn discover_plugins(folders: &PluginFolders) -> Discovery {
    let mut found = Discovery::default();
    let roots = [
        (&folders.bundled, Origin::Bundled),
        (&folders.external, Origin::External),
    ];
    for (root, origin) in roots {
        for (name, folder) in subfolders(root, &mut found.problems) {
            if origin == Origin::External || BUNDLED_PLUGINS.contains(&name.as_str()) {
                let package = PluginPackage::read(name, folder, origin, &mut found.problems);
                found.packages.push(package);
            }
        }
    }
    found
}

/// The folders inside `root`, without the leftovers of an install.
fn subfolders(root: &Path, problems: &mut Vec<Problem>) -> Vec<(String, PathBuf)> {
    let listed = fs::read_dir(root).and_then(|entries| entries.collect::<io::Result<Vec<_>>>());
    let entries = listed.unwrap_or_else(|error| {
        if error.kind() != ErrorKind::NotFound {
            let path = root.to_owned();
            problems.push(Problem { path, error });
        }
        Vec::new()
    });
    let mut folders: Vec<_> = entries
        .into_iter()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter_map(|path| Some((path.file_name()?.to_str()?.to_owned(), path)))
        .filter(|(name, _)| !crate::install::is_leftover(name))
        .collect();
    folders.sort_by_key(|(name, _)| name.to_lowercase());
    folders
}
