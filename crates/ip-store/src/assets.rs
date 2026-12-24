//! The images and videos of the profiles.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use ip_model::Guid;

use crate::atomic::{copy_new, temporary_of};
use crate::error::io_error;
use crate::media::is_media;
use crate::name::is_safe;
use crate::prune::entries;
use crate::{DataDir, Store, StoreError};

fn same_content(one: &Path, two: &Path) -> io::Result<bool> {
    if fs::metadata(one)?.len() != fs::metadata(two)?.len() {
        return Ok(false);
    }
    let mut one = BufReader::new(File::open(one)?);
    let mut two = BufReader::new(File::open(two)?);
    loop {
        let (left, right) = (one.fill_buf()?, two.fill_buf()?);
        let length = left.len().min(right.len());
        if length == 0 {
            return Ok(left.len() == right.len());
        }
        if left[..length] != right[..length] {
            return Ok(false);
        }
        one.consume(length);
        two.consume(length);
    }
}

/// Copies `source` over `target`, which is never seen half written.
fn copy_file(dir: &DataDir, source: &Path, target: &Path) -> Result<(), StoreError> {
    dir.prepare_write(target)?;
    let temporary = temporary_of(target);
    let copied = copy_new(source, &temporary).and_then(|()| fs::rename(&temporary, target));
    if copied.is_err() {
        // The error of the copy matters more than that of the tidying up.
        drop(fs::remove_file(&temporary));
    }
    copied.map_err(io_error("copy", source))
}

/// `name`, then `stem (2).ext`, `stem (3).ext`…
fn numbered(name: &str, number: u32) -> String {
    if number == 1 {
        return name.to_owned();
    }
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => format!("{stem} ({number}).{extension}"),
        _ => format!("{name} ({number})"),
    }
}

/// Copies `source`, an image or a video, into `folder` of the data folder and gives the
/// name it has there. A different file of the same name is left alone.
pub(crate) fn add_file(dir: &DataDir, folder: &Path, source: &Path) -> Result<String, StoreError> {
    let name = source.file_name().unwrap_or_default().to_string_lossy();
    if source.file_name().and_then(|name| name.to_str()).is_none() || !is_safe(&name) {
        return Err(StoreError::UnsafeName(name.into_owned()));
    }
    if !source.is_file() {
        let absent = io::Error::from(io::ErrorKind::NotFound);
        return Err(io_error("copy", source)(absent));
    }
    if !is_media(&name) {
        return Err(StoreError::NotAnImage(name.into_owned()));
    }
    dir.prepare_folder(folder)?;
    let mut number = 1;
    loop {
        let candidate = numbered(&name, number);
        let target = folder.join(&candidate);
        dir.check_no_link(&target)?;
        if !target.exists() {
            copy_file(dir, source, &target)?;
            return Ok(candidate);
        }
        if same_content(source, &target).map_err(io_error("compare", source))? {
            return Ok(candidate);
        }
        number += 1;
    }
}

impl Store {
    /// Brings an image or a video chosen by the user into the assets of a profile, and
    /// gives the name the item has to hold. Any other file is refused.
    pub fn add_asset(&self, profile: &Guid, source: &Path) -> Result<String, StoreError> {
        // One of the data folder itself, as a paste between profiles gives.
        if source.starts_with(self.dir().root()) {
            self.dir().check_no_link(source)?;
        }
        add_file(self.dir(), &self.dir().assets(profile), source)
    }

    /// Copies the images and videos of a profile to another one, such as its duplicate,
    /// and says how many.
    pub fn copy_assets(&self, from: &Guid, to: &Guid) -> Result<usize, StoreError> {
        let dir = self.dir();
        let (source, target) = (dir.assets(from), dir.assets(to));
        dir.check_no_link(&source)?;
        let mut files = entries(&source)?;
        files.retain(|path| {
            let name = path.file_name().and_then(|name| name.to_str());
            path.is_file() && name.is_some_and(is_media)
        });
        if !files.is_empty() {
            dir.prepare_folder(&target)?;
        }
        for file in &files {
            dir.check_no_link(file)?;
            let name = file.file_name().unwrap_or_default();
            copy_file(dir, file, &target.join(name))?;
        }
        Ok(files.len())
    }
}
