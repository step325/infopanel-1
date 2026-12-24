//! Writing an `.infopanel` archive (`SharedModel.ExportProfile`): `Profile.xml`,
//! `DisplayItems.xml` and `assets/`.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use ip_model::{DisplayItems, FileFormat, Profile, write_display_items, write_profile};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::aside::now;
use crate::atomic::{read_optional, write_through};
use crate::error::io_error;
use crate::name::sanitize;
use crate::prune::entries;
use crate::{Loaded, Store, StoreError, new_guid};

/// Extension of a profile archive.
const EXTENSION: &str = "infopanel";

/// Whether the name is that of a profile archive, whatever its case.
pub fn is_profile_archive(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|found| found.eq_ignore_ascii_case(EXTENSION))
}

/// The profile that leaves: what it looks like, not where it was on this desktop.
fn detached(profile: &Profile) -> Result<Profile, StoreError> {
    let mut copy = Profile {
        guid: new_guid()?,
        name: profile.name.clone(),
        width: profile.width,
        height: profile.height,
        show_fps: profile.show_fps,
        background_color: profile.background_color.clone(),
        font: profile.font.clone(),
        font_size: profile.font_size,
        color: profile.color.clone(),
        open_gl: profile.open_gl,
        font_scale: profile.font_scale,
        ..Profile::default()
    };
    copy.normalize();
    Ok(copy)
}

/// Adds the files of a folder under `assets/`, in the order of their names.
fn add_assets(zip: &mut ZipWriter<&mut File>, folder: &Path) -> Result<(), StoreError> {
    let mut files = entries(folder)?;
    files.retain(|path| path.is_file());
    files.sort();
    for path in files {
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(name) = name else {
            return Err(StoreError::UnsafeName(path.to_string_lossy().into_owned()));
        };
        let size = fs::metadata(&path).map_err(io_error("read", &path))?.len();
        let options = SimpleFileOptions::default().large_file(size >= u64::from(u32::MAX));
        zip.start_file(format!("assets/{name}"), options)?;
        let mut file = File::open(&path).map_err(io_error("read", &path))?;
        io::copy(&mut file, zip).map_err(io_error("export", &path))?;
    }
    Ok(())
}

/// Writes the whole archive into `file`.
fn fill(file: &mut File, documents: [(&str, &[u8]); 2], assets: &Path) -> Result<(), StoreError> {
    let mut zip = ZipWriter::new(file);
    for (name, bytes) in documents {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(bytes).map_err(io_error("export", assets))?;
    }
    add_assets(&mut zip, assets)?;
    zip.finish()?;
    Ok(())
}

impl Store {
    /// The items file as it is on disk; an empty list for a profile never saved.
    fn exported_items(&self, profile: &Profile) -> Result<Vec<u8>, StoreError> {
        if let Loaded::Damaged { aside, .. } = self.load_items(&profile.guid)? {
            return Err(StoreError::DamagedItems(aside));
        }
        let saved = read_optional(&self.dir().items(&profile.guid))?;
        Ok(saved.unwrap_or_else(|| write_display_items(&DisplayItems::default())))
    }

    /// Writes `name-seconds.infopanel` into `folder`, from what is saved on disk, and
    /// gives its path.
    pub fn export(&self, profile: &Profile, folder: &Path) -> Result<PathBuf, StoreError> {
        if !folder.is_dir() {
            let absent = io::Error::from(io::ErrorKind::NotFound);
            return Err(io_error("export into", folder)(absent));
        }
        let items = self.exported_items(profile)?;
        let document = write_profile(&detached(profile)?, &FileFormat::default());
        let name = sanitize(&profile.name).replace(' ', "_");
        let target = folder.join(format!("{name}-{}.{EXTENSION}", now()));
        let assets = self.dir().assets(&profile.guid);
        write_through(&target, |file| {
            let documents = [
                ("Profile.xml", document.as_slice()),
                ("DisplayItems.xml", items.as_slice()),
            ];
            fill(file, documents, &assets)
        })?;
        Ok(target)
    }
}
