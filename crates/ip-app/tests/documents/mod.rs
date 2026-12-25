//! The two documents that go with the Windows package, and the files of the repository.

#![allow(dead_code, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

pub fn readme() -> String {
    read("packaging/windows/LEGGIMI.txt").replace('\r', "")
}

pub fn checklist() -> String {
    read("docs/rust-port/COLLAUDO.md").replace('\r', "")
}
