//! The connected devices as `/sys` shows them. A sysfs says nothing of access:
//! opening may still be refused.

mod bulk;
mod hid;
mod scsi;
mod tty;
mod usb;

use std::fs;
use std::path::{Path, PathBuf};

use crate::{DeviceInfo, TransportKind};

/// A directory laid out as `/sys`.
#[derive(Debug, Clone)]
pub struct Sysfs {
    root: PathBuf,
}

impl Sysfs {
    /// The sysfs mounted at `root`.
    #[must_use]
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    /// The devices reached through `kind`; empty for what is not there.
    #[must_use]
    pub fn devices(&self, kind: TransportKind) -> Vec<DeviceInfo> {
        let list = |directory: &str| entries(&self.root.join(directory)).into_iter();
        match kind {
            TransportKind::Bulk => list("bus/usb/devices").filter_map(bulk::entry).collect(),
            TransportKind::Hid => list("class/hidraw").filter_map(hid::entry).collect(),
            TransportKind::Serial => list("class/tty").filter_map(tty::entry).collect(),
            TransportKind::Scsi => list("class/scsi_generic").filter_map(scsi::entry).collect(),
        }
    }
}

/// The entries of a directory, by name; none if it cannot be read.
fn entries(directory: &Path) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = read.flatten().map(|entry| entry.path()).collect();
    found.sort();
    found
}

/// The trimmed text of an attribute, if it has any.
fn attribute(directory: &Path, name: &str) -> Option<String> {
    let text = fs::read_to_string(directory.join(name)).ok()?;
    Some(text.trim().to_owned()).filter(|text| !text.is_empty())
}

/// The last part of a path.
fn name_of(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_str()?.to_owned())
}

/// The name of the driver bound to a node.
fn driver_of(directory: &Path) -> Option<String> {
    name_of(&fs::read_link(directory.join("driver")).ok()?)
}
