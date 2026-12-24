//! The folders of the plugins and the rule before anything there is run or written.
//!
//! Where the program is elevated, the folder of the added plugins and the one the hosts
//! write in are judged by the permissions of Windows ([`Guard`]); elsewhere both are in
//! the data folder and follow the rule about links of [`DataDir`]. The hosts write with
//! the rights of the program: where they do is looked at before every launch.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ip_plugins::{PluginFolders, host_settings_folder};
use ip_store::DataDir;

use super::Guard;

/// A name that is never made, to have the folders above it prepared.
const PROBE: &str = ".probe";
/// The previous folder of a plugin an install left (`ip_plugins`).
const OLD: &str = ".old.";

#[derive(Debug, Clone)]
pub(super) struct Places {
    pub(super) program: PathBuf,
    /// The folder of the added plugins.
    pub(super) external: PathBuf,
    /// Whether it is the protected folder of an elevated program.
    pub(super) protected: bool,
    pub(super) data: DataDir,
    /// Where the hosts of an elevated program write.
    pub(super) hosts: PathBuf,
    pub(super) guard: Arc<dyn Guard>,
}

fn text<E: ToString>(error: E) -> String {
    error.to_string()
}

impl Places {
    pub(super) fn folders(&self) -> PluginFolders {
        PluginFolders::beside(&self.program, &self.external)
    }

    /// Makes the folder of the added plugins; the error says what is wrong with it.
    pub(super) fn prepare(&self) -> Result<(), String> {
        if self.protected {
            return self.guard.prepare(&self.external);
        }
        let probe = self.external.join(PROBE);
        self.data.prepare_write(&probe).map_err(text)
    }

    /// Whether the host of `dll` may be launched.
    pub(super) fn may_run(&self, dll: &Path) -> Result<(), String> {
        self.vet_host()?;
        if !dll.starts_with(&self.external) {
            return Ok(());
        }
        if !self.protected {
            return self.data.check_no_link(dll).map_err(text);
        }
        let folder = dll.parent().unwrap_or(&self.external);
        self.guard.tree(folder)
    }

    /// Whether something may be installed in the folders `names` of the added plugins:
    /// what an update keeps of them must be as protected as what it installs.
    pub(super) fn may_write(&self, names: &[&str]) -> Result<(), String> {
        if self.protected {
            self.guard.folder(&self.external)?;
        } else {
            self.prepare()?;
        }
        let entries = fs::read_dir(&self.external).into_iter().flatten().flatten();
        for entry in entries {
            let found = entry.file_name().to_string_lossy().into_owned();
            let plugin = found.strip_prefix(OLD).unwrap_or(&found);
            if names.iter().any(|name| name.eq_ignore_ascii_case(plugin)) {
                self.judge(&entry.path())?;
            }
        }
        Ok(())
    }

    /// Whether what the folder of the added plugins holds may be installed as it is:
    /// the archives left there.
    pub(super) fn may_unpack(&self) -> Result<(), String> {
        self.judge(&self.external)
    }

    fn judge(&self, folder: &Path) -> Result<(), String> {
        if self.protected {
            self.guard.tree(folder)
        } else {
            self.data.check_no_link(folder).map_err(text)
        }
    }

    /// Whether `folder` of the added plugins may be removed.
    pub(super) fn may_remove(&self, folder: &Path) -> Result<(), String> {
        if self.protected {
            self.guard.folder(&self.external)
        } else {
            self.data.check_no_link(folder).map_err(text)
        }
    }

    /// The folder the hosts keep settings and logs in. Where the program is elevated it
    /// is one only administrators change.
    fn vet_host(&self) -> Result<(), String> {
        if self.protected {
            let prepared = self.guard.prepare(&self.hosts);
            let judged = prepared.and_then(|()| self.guard.tree(&self.hosts));
            return judged.map_err(|why| format!("the folder of the plugin hosts: {why}"));
        }
        self.vet_data()
    }

    /// Elsewhere they keep them in the data folder, which other programs of the user
    /// write too: a link left there would send their writes elsewhere.
    fn vet_data(&self) -> Result<(), String> {
        let root = self.data.root();
        let logs = root.join("InfoPanel").join("logs");
        for folder in [host_settings_folder(root), logs] {
            self.data.prepare_write(&folder.join(PROBE)).map_err(text)?;
            let entries = match fs::read_dir(&folder) {
                Ok(entries) => entries,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("{}: {error}", folder.display())),
            };
            for entry in entries {
                self.plain(&entry.map_err(text)?.path())?;
            }
        }
        Ok(())
    }

    /// Refuses a link, and a file that has another name somewhere else.
    fn plain(&self, path: &Path) -> Result<(), String> {
        self.data.check_no_link(path).map_err(text)?;
        if !path.is_file() {
            return Ok(());
        }
        let file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
        if ip_platform::has_other_names(&file).map_err(text)? {
            let name = path.display();
            return Err(format!(
                "{name} has another name elsewhere: delete it and start the program again"
            ));
        }
        Ok(())
    }

    /// The C# program keeps its added plugins where any program of the user may write:
    /// they are not copied, and the user is told to add them again.
    pub(super) fn original_note(&self) -> Option<String> {
        if !self.protected {
            return None;
        }
        let common = self.external.parent()?.parent()?;
        let original = common.join("InfoPanel").join("plugins");
        let mut entries = fs::read_dir(&original).ok()?.flatten();
        let holds = entries.any(|entry| {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            entry.path().is_dir() || name.ends_with(".zip")
        });
        holds.then(|| {
            format!(
                "The plugins of the C# InfoPanel in {} are not copied: add each of them \
                 again from its ZIP with \"Import Plugin\".",
                original.display()
            )
        })
    }
}
