//! A data folder of an elevated program, and links made to lead it elsewhere.

use std::path::Path;

use ip_model::{DisplayItem, DisplayItems, ImageItem};
use ip_store::{DataDir, Store, StoreError, Upgrade, fresh_settings};

use super::common::{TempDir, guid, put, read, snapshot};

/// A file of the user that no refusal may change.
pub const SECRET: &[u8] = b"not yours";

/// A strict data folder, `data`, beside a folder it must never touch.
pub struct Scene {
    pub root: TempDir,
    pub store: Store,
    pub outside: std::path::PathBuf,
}

impl Scene {
    pub fn new() -> Self {
        let root = TempDir::new();
        std::fs::create_dir_all(root.join("data")).unwrap();
        let outside = root.join("outside");
        put(outside.join("secret.png"), SECRET);
        let store = Store::new(DataDir::strict(root.join("data")));
        Self {
            root,
            store,
            outside,
        }
    }

    pub fn data(&self, path: &str) -> std::path::PathBuf {
        self.root.join("data").join(path)
    }

    /// Makes `data/path` a link to the folder outside.
    pub fn lead_out(&self, path: &str) {
        link(&self.outside, self.data(path));
    }

    /// Checks that `result` is the refusal of `data/path`, and that nothing outside was
    /// made, changed or removed.
    pub fn refused<T: std::fmt::Debug>(&self, result: Result<T, StoreError>, path: &str) {
        let wanted = self.data(path);
        match result {
            Err(StoreError::LinkInTheWay(found)) => assert_eq!(found, wanted),
            other => panic!("{path}: {other:?}"),
        }
        self.untouched();
    }

    /// [`Scene::refused`] when the folder outside holds more than the secret.
    pub fn refused_keeping<T: std::fmt::Debug>(
        &self,
        result: Result<T, StoreError>,
        path: &str,
        before: &[String],
    ) {
        match result {
            Err(StoreError::LinkInTheWay(found)) => assert_eq!(found, self.data(path)),
            other => panic!("{path}: {other:?}"),
        }
        let found: Vec<_> = snapshot(&self.outside).into_keys().collect();
        assert_eq!(found, before);
    }

    pub fn untouched(&self) {
        let found: Vec<_> = snapshot(&self.outside).into_keys().collect();
        assert_eq!(found, ["secret.png"]);
        assert_eq!(read(self.outside.join("secret.png")), SECRET);
    }

    /// Saves a profile that shows these files, and upgrades from the version that kept
    /// absolute paths.
    pub fn upgrade(&self, n: u8, files: &[&Path]) -> Result<Upgrade, StoreError> {
        save_images(&self.store, n, files);
        upgrade(&self.store)
    }
}

pub fn link(to: impl AsRef<Path>, at: impl AsRef<Path>) {
    std::fs::create_dir_all(at.as_ref().parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(to, at).unwrap();
}

/// The items of profile `n`: one image for each file, by its absolute path.
pub fn save_images(store: &Store, n: u8, files: &[&Path]) {
    let images = files.iter().map(|path| {
        let mut item = ImageItem::default();
        item.image.file_path = Some(path.to_str().unwrap().to_owned());
        DisplayItem::Image(item)
    });
    let list = DisplayItems {
        items: images.collect(),
        ..DisplayItems::default()
    };
    store.save_items(&guid(n), &list).unwrap();
}

pub fn upgrade(store: &Store) -> Result<Upgrade, StoreError> {
    let mut settings = fresh_settings();
    settings.version = 114;
    store.upgrade(&mut settings)
}
