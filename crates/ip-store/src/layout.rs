//! The files under the data folder, as the C# program lays them out.

use std::path::{Path, PathBuf};

use ip_model::Guid;

/// A data folder. Nothing is created until something is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDir(PathBuf);

impl DataDir {
    /// The data folder at `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self(root.into())
    }

    /// The folder itself.
    pub fn root(&self) -> &Path {
        &self.0
    }

    /// `settings.xml`.
    pub fn settings(&self) -> PathBuf {
        self.0.join("settings.xml")
    }

    /// `profiles.xml`.
    pub fn profile_list(&self) -> PathBuf {
        self.0.join("profiles.xml")
    }

    /// The folder of the display items.
    pub fn profiles(&self) -> PathBuf {
        self.0.join("profiles")
    }

    /// The display items of a profile.
    pub fn items(&self, profile: &Guid) -> PathBuf {
        self.profiles().join(format!("{profile}.xml"))
    }

    /// The folder of the images and videos of every profile.
    pub fn assets_root(&self) -> PathBuf {
        self.0.join("assets")
    }

    /// The images and videos of a profile.
    pub fn assets(&self, profile: &Guid) -> PathBuf {
        self.assets_root().join(profile.to_string())
    }

    /// The copy the editor keeps of unsaved display items.
    pub fn autosave_items(&self, profile: &Guid) -> PathBuf {
        let folder = self.0.join("autosave").join("profiles");
        folder.join(format!("{profile}.xml"))
    }

    /// The plugins that are switched off.
    pub fn plugin_states(&self) -> PathBuf {
        self.0.join("plugins.bin")
    }
}
