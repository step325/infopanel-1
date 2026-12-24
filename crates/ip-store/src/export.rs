//! Writing an `.infopanel` archive (`SharedModel.ExportProfile`): `Profile.xml`,
//! `DisplayItems.xml` and `assets/`.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use ip_model::{
    DisplayItems, FileFormat, Profile, read_display_items, write_display_items, write_profile,
};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::aside::{kept_aside, now};
use crate::atomic::{backup_of, read_optional, write_through};
use crate::error::io_error;
use crate::name::sanitize;
use crate::prune::entries;
use crate::{DataDir, Store, StoreError, new_guid};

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

/// `stem.infopanel` in `folder`, or if it is taken `stem-2.infopanel`, `stem-3`…
fn free_archive(folder: &Path, stem: &str) -> PathBuf {
    let mut target = folder.join(format!("{stem}.{EXTENSION}"));
    let mut number = 2_u64;
    while target.exists() {
        target = folder.join(format!("{stem}-{number}.{EXTENSION}"));
        number += 1;
    }
    target
}

/// Adds the files of a folder under `assets/`, in the order of their names.
fn add_assets(
    dir: &DataDir,
    zip: &mut ZipWriter<&mut File>,
    folder: &Path,
) -> Result<(), StoreError> {
    let mut files = entries(folder)?;
    files.retain(|path| path.is_file());
    files.sort();
    for path in files {
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(name) = name else {
            return Err(StoreError::UnsafeName(path.to_string_lossy().into_owned()));
        };
        dir.check_no_link(&path)?;
        let size = fs::metadata(&path).map_err(io_error("read", &path))?.len();
        let options = SimpleFileOptions::default().large_file(size >= u64::from(u32::MAX));
        zip.start_file(format!("assets/{name}"), options)?;
        let mut file = File::open(&path).map_err(io_error("read", &path))?;
        io::copy(&mut file, zip).map_err(io_error("export", &path))?;
    }
    Ok(())
}

/// Writes the whole archive into `file`.
fn fill(
    dir: &DataDir,
    file: &mut File,
    documents: [(&str, &[u8]); 2],
    assets: &Path,
) -> Result<(), StoreError> {
    let mut zip = ZipWriter::new(file);
    for (name, bytes) in documents {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(bytes).map_err(io_error("export", assets))?;
    }
    add_assets(dir, &mut zip, assets)?;
    zip.finish()?;
    Ok(())
}

impl Store {
    /// The items file as it is on disk; an empty list for a profile never saved. Nothing
    /// is restored or moved: that is for [`Store::load_items`], which says so.
    fn exported_items(&self, profile: &Profile) -> Result<Vec<u8>, StoreError> {
        let path = self.dir().items(&profile.guid);
        // What the archive takes is read for the user.
        self.dir().check_no_link(&path)?;
        if let Some(saved) = read_optional(&path)? {
            return match read_display_items(&saved) {
                Ok(_) => Ok(saved),
                Err(_) => Err(StoreError::DamagedItems(path)),
            };
        }
        // Gone, though something was saved once: not a profile without items.
        if let Some(aside) = kept_aside(&path)? {
            return Err(StoreError::DamagedItems(aside));
        }
        if backup_of(&path).exists() {
            return Err(StoreError::DamagedItems(path));
        }
        Ok(write_display_items(&DisplayItems::default()))
    }

    /// Writes `name-seconds.infopanel` into `folder`, from what is saved on disk, and
    /// gives its path. No file already there is replaced.
    pub fn export(&self, profile: &Profile, folder: &Path) -> Result<PathBuf, StoreError> {
        if !folder.is_dir() {
            let absent = io::Error::from(io::ErrorKind::NotFound);
            return Err(io_error("export into", folder)(absent));
        }
        let items = self.exported_items(profile)?;
        let document = write_profile(&detached(profile)?, &FileFormat::default());
        let name = sanitize(&profile.name).replace(' ', "_");
        let target = free_archive(folder, &format!("{name}-{}", now()));
        let assets = self.dir().assets(&profile.guid);
        write_through(&target, |file| {
            let documents = [
                ("Profile.xml", document.as_slice()),
                ("DisplayItems.xml", items.as_slice()),
            ];
            fill(self.dir(), file, documents, &assets)
        })?;
        Ok(target)
    }
}
