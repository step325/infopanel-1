//! The files under the data folder, as the C# program lays them out.

use std::path::{Path, PathBuf};

use ip_model::Guid;

use crate::atomic::sibling;

/// A data folder. Nothing is created until something is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDir {
    root: PathBuf,
    strict: bool,
}

impl DataDir {
    /// The data folder at `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            strict: false,
        }
    }

    /// The data folder of a program that runs as administrator: nothing is written,
    /// moved or removed through a link or junction there, see
    /// [`DataDir::prepare_write`], and neither the first copy nor the upgrade of old
    /// profiles follows one.
    pub fn strict(root: impl Into<PathBuf>) -> Self {
        // Rebuilt from its parts: a separator at the end would have a link followed.
        Self {
            root: root.into().components().collect(),
            strict: true,
        }
    }

    /// Whether this is the strict mode of [`DataDir::strict`].
    pub fn is_strict(&self) -> bool {
        self.strict
    }

    /// The folder named like this one with `.suffix` added, in the same mode.
    pub(crate) fn beside(&self, suffix: &str) -> Self {
        Self {
            root: sibling(&self.root, suffix),
            strict: self.strict,
        }
    }

    /// The folder itself.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `settings.xml`.
    pub fn settings(&self) -> PathBuf {
        self.root.join("settings.xml")
    }

    /// `profiles.xml`.
    pub fn profile_list(&self) -> PathBuf {
        self.root.join("profiles.xml")
    }

    /// The folder of the display items.
    pub fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }

    /// The display items of a profile.
    pub fn items(&self, profile: &Guid) -> PathBuf {
        self.profiles().join(format!("{profile}.xml"))
    }

    /// The folder of the images and videos of every profile.
    pub fn assets_root(&self) -> PathBuf {
        self.root.join("assets")
    }

    /// The images and videos of a profile.
    pub fn assets(&self, profile: &Guid) -> PathBuf {
        self.assets_root().join(profile.to_string())
    }

    /// The folder of the copies of unsaved display items.
    pub(crate) fn autosaves(&self) -> PathBuf {
        self.root.join("autosave").join("profiles")
    }

    /// The copy the editor keeps of unsaved display items.
    pub fn autosave_items(&self, profile: &Guid) -> PathBuf {
        self.autosaves().join(format!("{profile}.xml"))
    }

    /// The plugins that are switched off.
    pub fn plugin_states(&self) -> PathBuf {
        self.root.join("plugins.bin")
    }
}
