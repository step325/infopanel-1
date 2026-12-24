//! Takes a sample of the memories of this PC and saves it.

use std::path::Path;

use super::copy::stable_copy;
use super::monitor::MAX_REMOTES;
use super::scrub::scrub;
use super::{CodePage, Memory, MemorySource, Sample, SampleError};
use crate::HwInfoKey;

/// Most bytes taken from a memory whose header makes no sense.
const RAW_LIMIT: usize = 8 * 1024 * 1024;

/// What ended up in a sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleReport {
    /// Connections saved.
    pub connections: Vec<i32>,
    /// Connections that could not be understood: only the names of this PC are masked in
    /// them, not the computer names and serial numbers of the sensor groups.
    pub not_cleaned: Vec<i32>,
}

/// Saves the local memory and the remote ones to `path`, with computer names and serial
/// numbers masked. It fails only if the local memory cannot be opened or the file written.
pub fn save_sample<S: MemorySource>(
    source: &mut S,
    path: &Path,
) -> Result<SampleReport, SampleError> {
    let private = source.private_names();
    let mut sample = Sample {
        code_page: source.code_page_number(),
        memories: Vec::new(),
    };
    let code_page = CodePage::from_number(sample.code_page).unwrap_or_default();
    let mut report = SampleReport {
        connections: Vec::new(),
        not_cleaned: Vec::new(),
    };
    let mut add = |remote: i32, memory: S::Memory| {
        let mut bytes = stable_copy(&memory).unwrap_or_else(|_| memory.copy(RAW_LIMIT));
        if !scrub(&mut bytes, &private, code_page) {
            report.not_cleaned.push(remote);
        }
        report.connections.push(remote);
        sample.memories.push((remote, bytes));
    };
    add(HwInfoKey::LOCAL, source.open(HwInfoKey::LOCAL)?);
    for remote in 1..=MAX_REMOTES {
        let Ok(memory) = source.open(remote) else {
            break;
        };
        add(remote, memory);
    }
    sample.save(path)?;
    Ok(report)
}
