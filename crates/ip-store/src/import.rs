//! Reading an `.infopanel` archive (`SharedModel.ImportProfile`) as a new profile.
//! Nothing stays behind when it fails.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use ip_model::{DisplayItems, Guid, ModelError, Profile, read_display_items, read_profile};
use zip::ZipArchive;

use crate::archive::{ITEMS, PROFILE, Plan, plan};
use crate::atomic::replace;
use crate::error::io_error;
use crate::media::is_media;
use crate::{DataDir, Store, StoreError, new_guid};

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
    /// How many assets of the archive were left out, being neither images nor videos.
    pub skipped: usize,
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
    dir: &DataDir,
    zip: &mut Archive,
    assets: &[(usize, String)],
    folder: &Path,
    left: &mut u64,
) -> Result<(), StoreError> {
    dir.prepare_folder(folder)?;
    for (index, name) in assets {
        let target = folder.join(name);
        dir.prepare_write(&target)?;
        // A name met twice: the later entry wins, in a file of its own.
        dir.remove_file(&target)?;
        let mut file = File::create_new(&target).map_err(io_error("create", &target))?;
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
        let dir = self.dir();
        let target = dir.assets(profile);
        if !plan.assets.is_empty() {
            let staging: PathBuf = dir.root().join(format!("import-{profile}.tmp"));
            let moved = assets_into(dir, zip, &plan.assets, &staging, left)
                .and_then(|()| dir.rename(&staging, &target));
            if moved.is_err() {
                // The error of the import matters more than that of the tidying up.
                drop(dir.remove_tree(&staging));
                return moved;
            }
        }
        let written = replace(dir, &dir.items(profile), items);
        if written.is_err() {
            drop(dir.remove_tree(&target));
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
        let mut plan = plan(&names)?;
        let listed = plan.assets.len();
        plan.assets.retain(|(_, name)| is_media(name));
        let skipped = listed - plan.assets.len();
        let mut left = limits.bytes;
        let (_, (mut profile, _)) =
            document(&mut zip, plan.profile, PROFILE, read_profile, &mut left)?;
        let (bytes, items) = document(&mut zip, plan.items, ITEMS, read_display_items, &mut left)?;
        profile.guid = new_guid()?;
        profile.name = format!("[Import] {}", profile.name);
        profile.normalize();
        self.unpack(&mut zip, &plan, &profile.guid, &bytes, &mut left)?;
        Ok(Imported {
            profile,
            items,
            skipped,
        })
    }
}
