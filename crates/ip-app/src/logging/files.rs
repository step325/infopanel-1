//! The files of the log, named as Serilog names them: `infopanel-YYYYMMDD.log`, then
//! `_001`, `_002` when one is full. Their names sort by age.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use ip_dotnet::DateTimeValue;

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
    pub(super) fn new(folder: &Path, limits: Limits) -> Self {
        Self {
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

    fn open(&mut self, day: String, sequence: u32) -> std::io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let path = self.folder.join(name(&day, sequence));
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let size = file.metadata()?.len();
        self.open = Some(Open {
            file,
            day,
            sequence,
            size,
        });
        self.forget_old();
        Ok(())
    }

    fn forget_old(&self) {
        let names = present(&self.folder);
        let extra = names.len().saturating_sub(self.limits.files.max(1));
        for old in &names[..extra] {
            // One in use, or already gone, is left for the next time.
            drop(fs::remove_file(self.folder.join(old)));
        }
    }

    pub(super) fn append(&mut self, time: DateTimeValue, line: &str) {
        let day = format!("{:04}{:02}{:02}", time.year, time.month, time.day);
        let length = line.len() as u64;
        if let Some(sequence) = self.target(&day, length)
            && self.open(day, sequence).is_err()
        {
            self.open = None;
        }
        let Some(open) = &mut self.open else {
            return;
        };
        if open.file.write_all(line.as_bytes()).is_ok() {
            open.size += length;
        }
    }
}
