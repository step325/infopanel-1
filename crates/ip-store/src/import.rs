//! Reading an `.infopanel` archive (`SharedModel.ImportProfile`) as a new profile.
//! Nothing stays behind when it fails.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use ip_model::{DisplayItems, Guid, ModelError, Profile, read_display_items, read_profile};
use zip::ZipArchive;

use crate::archive::{ITEMS, PROFILE, Plan, plan};
use crate::atomic::replace;
use crate::error::io_error;
use crate::{Store, StoreError, new_guid};

/// Far larger than any document of the program.
const LARGEST_DOCUMENT: u64 = 16 * 1024 * 1024;

/// How much an archive may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportLimits {
    /// Entries, folders included.
    pub entries: usize,
    /// Bytes once uncompressed, all files together.
    pub bytes: u64,
}

impl Default for ImportLimits {
    fn default() -> Self {
        Self {
            entries: 10_000,
            bytes: 4 * 1024 * 1024 * 1024,
        }
    }
}

/// A profile whose files are now in the data folder.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// To be added to the list of profiles and saved.
    pub profile: Profile,
    /// Its display items, as saved. Their HWiNFO sensors may be those of another
    /// computer: [`crate::rebind_hwinfo`] is still to be applied, once the sensors have
    /// been read, and the items saved again.
    pub items: DisplayItems,
}

type Archive = ZipArchive<File>;

/// Uncompresses an entry into `sink`, and takes its size from what is left.
fn extract(
    zip: &mut Archive,
    index: usize,
    sink: &mut impl Write,
    target: &Path,
    left: &mut u64,
) -> Result<(), StoreError> {
    let entry = zip.by_index(index)?;
    let copied = io::copy(&mut entry.take(left.saturating_add(1)), sink);
    let copied = copied.map_err(io_error("extract", target))?;
    *left = left.checked_sub(copied).ok_or(StoreError::TooLarge)?;
    Ok(())
}

/// The bytes of a document and what they say.
fn document<T>(
    zip: &mut Archive,
    index: usize,
    entry: &'static str,
    parse: impl Fn(&[u8]) -> Result<T, ModelError>,
    left: &mut u64,
) -> Result<(Vec<u8>, T), StoreError> {
    let mut bytes = Vec::new();
    let mut budget = LARGEST_DOCUMENT.min(*left);
    let before = budget;
    extract(zip, index, &mut bytes, Path::new(entry), &mut budget)?;
    *left -= before - budget;
    let value = parse(&bytes).map_err(|source| StoreError::Unreadable { entry, source })?;
    Ok((bytes, value))
}

fn assets_into(
    zip: &mut Archive,
    assets: &[(usize, String)],
    folder: &Path,
    left: &mut u64,
) -> Result<(), StoreError> {
    fs::create_dir_all(folder).map_err(io_error("create", folder))?;
    for (index, name) in assets {
        let target = folder.join(name);
        let mut file = File::create(&target).map_err(io_error("create", &target))?;
        extract(zip, *index, &mut file, &target, left)?;
    }
    Ok(())
}

impl Store {
    /// Extracts the assets aside and moves them in place, then writes the items.
    fn unpack(
        &self,
        zip: &mut Archive,
        plan: &Plan,
        profile: &Guid,
        items: &[u8],
        left: &mut u64,
    ) -> Result<(), StoreError> {
        let target = self.dir().assets(profile);
        if !plan.assets.is_empty() {
            let staging: PathBuf = self.dir().root().join(format!("import-{profile}.tmp"));
            let root = self.dir().assets_root();
            let moved = assets_into(zip, &plan.assets, &staging, left).and_then(|()| {
                fs::create_dir_all(&root).map_err(io_error("create", &root))?;
                fs::rename(&staging, &target).map_err(io_error("create", &target))
            });
            if moved.is_err() {
                // The error of the import matters more than that of the tidying up.
                drop(fs::remove_dir_all(&staging));
                return moved;
            }
        }
        let written = replace(&self.dir().items(profile), items);
        if written.is_err() {
            drop(fs::remove_dir_all(&target));
        }
        written
    }

    /// [`Store::import_with`] the usual limits.
    pub fn import(&self, archive: &Path) -> Result<Imported, StoreError> {
        self.import_with(archive, ImportLimits::default())
    }

    /// Imports an archive as a new profile, named `[Import] …`, with a new identifier.
    /// The list of profiles is not touched.
    pub fn import_with(
        &self,
        archive: &Path,
        limits: ImportLimits,
    ) -> Result<Imported, StoreError> {
        let file = File::open(archive).map_err(io_error("open", archive))?;
        let mut zip = ZipArchive::new(file)?;
        if zip.len() > limits.entries {
            return Err(StoreError::TooLarge);
        }
        let mut names = Vec::with_capacity(zip.len());
        for index in 0..zip.len() {
            names.push(zip.by_index(index)?.name()?.into_owned());
        }
        let plan = plan(&names)?;
        let mut left = limits.bytes;
        let (_, (mut profile, _)) =
            document(&mut zip, plan.profile, PROFILE, read_profile, &mut left)?;
        let (bytes, items) = document(&mut zip, plan.items, ITEMS, read_display_items, &mut left)?;
        profile.guid = new_guid()?;
        profile.name = format!("[Import] {}", profile.name);
        profile.normalize();
        self.unpack(&mut zip, &plan, &profile.guid, &bytes, &mut left)?;
        Ok(Imported { profile, items })
    }
}
