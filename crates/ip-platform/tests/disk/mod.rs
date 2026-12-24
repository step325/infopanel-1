//! A made up disk for the judgement of a program, on paths that Linux can split too:
//! everything on it is as under `Program Files` unless a test says otherwise.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ip_platform::{Disk, Element, PlatformError, Security, judge_program};

use crate::acl::{FOLDER, PROGRAM, usual};

pub const DIRECTORY: u32 = 0x10;
pub const ARCHIVE: u32 = 0x20;
pub const REPARSE_POINT: u32 = 0x400;

pub struct Fake {
    pub program_folders: Vec<PathBuf>,
    pub fixed: bool,
    /// What a path resolves to; itself when absent, nothing when `None`.
    pub resolved: BTreeMap<PathBuf, Option<PathBuf>>,
    pub folders: BTreeMap<PathBuf, Vec<PathBuf>>,
    /// Attributes and security of the elements that are not the usual ones.
    pub elements: BTreeMap<PathBuf, Element>,
    pub unreadable: BTreeSet<PathBuf>,
    /// Listed in their folder and no longer there when read.
    pub gone: BTreeSet<PathBuf>,
    /// Read, and gone by the time it is asked whether they are there.
    pub leaving: BTreeSet<PathBuf>,
}

impl Fake {
    /// The program alone in its folder under `Program Files`.
    pub fn installed() -> Self {
        let mut fake = Self {
            program_folders: vec!["/disk/Program Files".into()],
            fixed: true,
            resolved: BTreeMap::new(),
            folders: BTreeMap::new(),
            elements: BTreeMap::new(),
            unreadable: BTreeSet::new(),
            gone: BTreeSet::new(),
            leaving: BTreeSet::new(),
        };
        fake.folders.insert(FOLDER.into(), Vec::new());
        fake.file(PROGRAM);
        fake
    }

    /// Lists `path` in its folder, which is listed in its own up to the program's.
    fn listed(&mut self, path: &Path) {
        let Some(parent) = path.parent() else { return };
        if parent != Path::new(FOLDER) && !self.folders.contains_key(parent) {
            self.folder(parent.to_str().unwrap_or_default());
        }
        let inside = self.folders.entry(parent.into()).or_default();
        inside.push(path.into());
    }

    pub fn file(&mut self, path: &str) {
        self.listed(Path::new(path));
    }

    pub fn folder(&mut self, path: &str) {
        self.listed(Path::new(path));
        self.folders.entry(path.into()).or_default();
    }

    /// Gives `path` other attributes or another security.
    pub fn set(&mut self, path: &str, attributes: u32, security: Security) {
        let element = Element {
            attributes,
            security,
        };
        self.elements.insert(path.into(), element);
    }

    pub fn judge(&self, program: &str) -> Result<PathBuf, PlatformError> {
        judge_program(Path::new(program), self)
    }
}

impl Disk for Fake {
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        let known = self.resolved.get(path);
        known.cloned().unwrap_or_else(|| Some(path.into()))
    }

    fn on_fixed_drive(&self, _path: &Path) -> bool {
        self.fixed
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        self.program_folders.clone()
    }

    fn vanished(&self, path: &Path) -> bool {
        self.gone.contains(path) || self.leaving.contains(path)
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        let readable = !self.unreadable.contains(folder) && !self.gone.contains(folder);
        readable.then(|| self.folders.get(folder).cloned().unwrap_or_default())
    }

    fn read(&self, path: &Path) -> Option<Element> {
        let unreadable = self.unreadable.contains(path) && !self.folders.contains_key(path);
        if unreadable || self.gone.contains(path) {
            return None;
        }
        let usual_one = || Element {
            attributes: match self.folders.contains_key(path) {
                true => DIRECTORY,
                false => ARCHIVE,
            },
            security: usual(path),
        };
        Some(self.elements.get(path).cloned().unwrap_or_else(usual_one))
    }
}
