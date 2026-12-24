//! Temporary folders and the files the tests put in them.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::SystemTime;

use ip_model::{Guid, Listed, Profile, Profiles};
use ip_store::{DataDir, Store};

/// A folder of its own, removed at the end of the test.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let next = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ip-store-test-{}-{next}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A store over an empty temporary folder.
pub fn store() -> (TempDir, Store) {
    let folder = TempDir::new();
    let store = Store::new(DataDir::new(folder.path()));
    (folder, store)
}

pub fn put(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) {
    let path = path.as_ref();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

pub fn read(path: impl AsRef<Path>) -> Vec<u8> {
    let path = path.as_ref();
    std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every file and folder under `root`, with content and modification time.
pub fn snapshot(root: &Path) -> BTreeMap<String, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap();
            let mut name = relative.to_str().unwrap().replace('\\', "/");
            let time = path.metadata().unwrap().modified().unwrap();
            let bytes = if path.is_dir() {
                pending.push(path.clone());
                name.push('/');
                Vec::new()
            } else {
                read(&path)
            };
            found.insert(name, (bytes, time));
        }
    }
    found
}

/// The names in [`snapshot`].
pub fn names(root: &Path) -> Vec<String> {
    snapshot(root).into_keys().collect()
}

/// Names of the entries directly in `folder` that start with `start`.
pub fn starting(folder: &Path, start: &str) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder).unwrap();
    let paths = entries.map(|entry| entry.unwrap().path());
    let named = |path: &PathBuf| {
        let name = path.file_name().unwrap().to_str().unwrap();
        name.starts_with(start)
    };
    paths.filter(named).collect()
}

pub fn guid(n: u8) -> Guid {
    let mut bytes = [0x11; 16];
    bytes[15] = n;
    Guid::from_bytes(bytes)
}

pub fn profile(n: u8) -> Profile {
    Profile {
        guid: guid(n),
        name: format!("Profile {n}"),
        ..Profile::default()
    }
}

pub fn profiles(numbers: &[u8]) -> Profiles {
    let listed = numbers.iter().map(|&n| Listed::Known(profile(n)));
    Profiles {
        profiles: listed.collect(),
        ..Profiles::default()
    }
}

/// A file of the tests of `ip-model`, written by .NET.
pub fn model_data(name: &str) -> Vec<u8> {
    read(format!(
        "{}/../ip-model/tests/data/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

/// A file of this crate's tests, written by `tools/oracle/archive`.
pub fn data(name: &str) -> PathBuf {
    PathBuf::from(format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR")))
}

/// An archive with these entries, names written as they are.
pub fn zip_of(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, bytes) in entries {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(*name, options).unwrap();
        std::io::Write::write_all(&mut zip, bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// The names and contents of an archive.
pub fn unzip(path: &Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut entries = Vec::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).unwrap();
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut bytes).unwrap();
        entries.push((entry.name().unwrap().into_owned(), bytes));
    }
    entries
}
