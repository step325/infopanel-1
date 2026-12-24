//! The files of the log, named as Serilog names them: `infopanel-YYYYMMDD.log`, then
//! `_001`, `_002` when one is full. Their names sort by age.
//!
//! In the data folder of the elevated program nothing is made, written or removed
//! through a link, nor appended to a file that has another name.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use ip_dotnet::DateTimeValue;
use ip_platform::has_other_names;
use ip_store::{DataDir, StoreError};

use super::Limits;

const PREFIX: &str = "infopanel-";
const SUFFIX: &str = ".log";

struct Open {
    file: File,
    day: String,
    sequence: u32,
    size: u64,
}

pub(super) struct Files {
    /// Asked before anything is written; judges only in the strict mode.
    data: DataDir,
    folder: PathBuf,
    limits: Limits,
    open: Option<Open>,
}

fn name(day: &str, sequence: u32) -> String {
    match sequence {
        0 => format!("{PREFIX}{day}{SUFFIX}"),
        _ => format!("{PREFIX}{day}_{sequence:03}{SUFFIX}"),
    }
}

/// The names of the log files of `folder`, the oldest first.
fn present(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(PREFIX) && name.ends_with(SUFFIX))
        .collect();
    names.sort();
    names
}

/// The sequence of the latest file of `day`, 0 without one.
fn latest(folder: &Path, day: &str) -> u32 {
    let start = format!("{PREFIX}{day}_");
    present(folder)
        .iter()
        .filter_map(|name| {
            name.strip_prefix(&start)?
                .strip_suffix(SUFFIX)?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0)
}

impl Files {
    pub(super) fn new(data: DataDir, folder: &Path, limits: Limits) -> Self {
        Self {
            data,
            folder: folder.to_path_buf(),
            limits,
            open: None,
        }
    }

    /// Which file the next line of `length` bytes goes to.
    fn target(&self, day: &str, length: u64) -> Option<u32> {
        match &self.open {
            Some(open) if open.day == day => {
                let full = open.size > 0 && open.size + length > self.limits.max_bytes;
                full.then_some(open.sequence + 1)
            }
            _ => {
                let sequence = latest(&self.folder, day);
                let size = fs::metadata(self.folder.join(name(day, sequence)));
                let size = size.map_or(0, |found| found.len());
                let full = size > 0 && size + length > self.limits.max_bytes;
                Some(sequence + u32::from(full))
            }
        }
    }

    /// Opens the file the next line goes to. An error is the refusal of the rule about
    /// links; what the system could not do is tried again at the next line.
    fn open(&mut self, day: String, sequence: u32) -> Result<(), String> {
        let path = self.folder.join(name(&day, sequence));
        match self.data.prepare_write(&path) {
            Ok(()) => {}
            Err(refused @ StoreError::LinkInTheWay(_)) => return Err(refused.to_string()),
            Err(_) => return Ok(()),
        }
        let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) else {
            return Ok(());
        };
        // A hard link looks like any file: asked to the open one, before writing.
        if self.data.is_strict() && has_other_names(&file).unwrap_or(true) {
            let path = path.display();
            return Err(format!(
                "{path} has another name, a hard link, or it cannot be told: remove it"
            ));
        }
        let Ok(metadata) = file.metadata() else {
            return Ok(());
        };
        self.open = Some(Open {
            file,
            day,
            sequence,
            size: metadata.len(),
        });
        self.forget_old();
        Ok(())
    }

    fn forget_old(&self) {
        let names = present(&self.folder);
        let extra = names.len().saturating_sub(self.limits.files.max(1));
        for old in &names[..extra] {
            let old = self.folder.join(old);
            // One in use, already gone or behind a link is left for the next time.
            if self.data.check_no_link(&old).is_ok() {
                drop(fs::remove_file(old));
            }
        }
    }

    /// Writes a line; the error says why there is to be no log file.
    pub(super) fn append(&mut self, time: DateTimeValue, line: &str) -> Result<(), String> {
        let day = format!("{:04}{:02}{:02}", time.year, time.month, time.day);
        let length = line.len() as u64;
        if let Some(sequence) = self.target(&day, length) {
            self.open = None;
            self.open(day, sequence)?;
        }
        if let Some(open) = &mut self.open
            && open.file.write_all(line.as_bytes()).is_ok()
        {
            open.size += length;
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests;
