//! The automatic copy of unsaved changes, which the editor keeps beside the profiles.

use std::fs;
use std::io;

use ip_model::{DisplayItems, Guid, read_display_items, write_display_items};

use crate::aside::MARK;
use crate::atomic::backup_of;
use crate::error::io_error;
use crate::store::save_over;
use crate::{Damage, Store, StoreError};

/// Whether `name` is that of a damaged copy of `file`: the mark and digits, nothing else.
fn is_aside_of(name: &str, file: &str) -> bool {
    let rest = name
        .strip_prefix(file)
        .and_then(|rest| rest.strip_prefix('.'));
    let seconds = rest.and_then(|rest| rest.strip_prefix(MARK));
    seconds.is_some_and(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
}

impl Store {
    /// Writes the automatic copy of the items of a profile, as safely as its file.
    pub fn save_autosave(&self, profile: &Guid, list: &DisplayItems) -> Result<(), StoreError> {
        let path = self.dir().autosave_items(profile);
        let bytes = write_display_items(list);
        save_over(self.dir(), &path, &bytes, |present| {
            read_display_items(present).map_err(Damage::Unreadable)
        })
    }

    /// Removes the automatic copy of a profile, the version before it and the damaged
    /// ones set aside. What is not there is no error.
    pub fn remove_autosaves(&self, profile: &Guid) -> Result<(), StoreError> {
        let copy = self.dir().autosave_items(profile);
        self.dir().remove_file(&copy)?;
        self.dir().remove_file(&backup_of(&copy))?;
        self.remove_damaged_autosaves(profile)
    }

    /// Removes the damaged copies set aside from the automatic copy of a profile, which
    /// are of no use once its items are saved or read again. Only regular files: links
    /// are not followed and folders are not entered.
    pub fn remove_damaged_autosaves(&self, profile: &Guid) -> Result<(), StoreError> {
        let copy = self.dir().autosave_items(profile);
        let folder = self.dir().autosaves();
        let file = copy.file_name().unwrap_or_default().to_string_lossy();
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(io_error("list", &folder)(error)),
        };
        for entry in entries {
            let entry = entry.map_err(io_error("list", &folder))?;
            let path = entry.path();
            let name = entry.file_name();
            if !name.to_str().is_some_and(|name| is_aside_of(name, &file)) {
                continue;
            }
            if entry
                .file_type()
                .map_err(io_error("read", &path))?
                .is_file()
            {
                self.dir().remove_file(&path)?;
            }
        }
        Ok(())
    }
}
