//! Takes a sample of the memories of this PC and saves it.

use std::path::Path;

use super::copy::stable_copy;
use super::monitor::MAX_REMOTES;
use super::scrub::scrub;
use super::{Header, Memory, MemorySource, Sample, SampleError};
use crate::HwInfoKey;

/// Most bytes taken from a memory whose header makes no sense.
const RAW_LIMIT: usize = 8 * 1024 * 1024;

/// What to do with the bytes of a memory that cannot be cleaned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Uncleaned {
    /// Leave them out: of a memory not understood (or marked dead) only the header is
    /// saved, and of the others what the header describes.
    #[default]
    Drop,
    /// Save them, with only the names of this PC masked. Only on the user's request.
    Keep,
}

/// What ended up in a sample.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SampleReport {
    /// Connections saved.
    pub connections: Vec<i32>,
    /// Connections that could not be understood: the computer names and serial numbers of
    /// their sensor groups are not masked. See [`Uncleaned`] for what was saved.
    pub not_cleaned: Vec<i32>,
    /// Names of this PC that the code page cannot write: they were looked for only in
    /// UTF-8, so the sample may still hold them.
    pub names_not_cleaned: Vec<String>,
    /// Texts in parentheses left in the sample, for the user to check before sending it.
    pub skipped: Vec<String>,
}

/// Saves the local memory and the remote ones to `path`, with computer names and serial
/// numbers masked. It fails only if the local memory cannot be opened or the file written.
pub fn save_sample<S: MemorySource>(
    source: &mut S,
    path: &Path,
    uncleaned: Uncleaned,
) -> Result<SampleReport, SampleError> {
    let private = source.private_names();
    let mut sample = Sample {
        code_page: source.code_page_number(),
        memories: Vec::new(),
    };
    let code_page = sample.code_page;
    let mut report = SampleReport::default();
    let mut add = |remote: i32, memory: S::Memory| {
        let mut bytes = stable_copy(&memory).unwrap_or_else(|_| memory.copy(RAW_LIMIT));
        let scrubbed = scrub(&mut bytes, &private, code_page);
        if scrubbed.understood.is_none() {
            report.not_cleaned.push(remote);
        }
        if uncleaned == Uncleaned::Drop {
            bytes.truncate(scrubbed.understood.unwrap_or(Header::SIZE));
        }
        add_new(&mut report.names_not_cleaned, scrubbed.unsearched);
        add_new(&mut report.skipped, scrubbed.skipped);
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

/// Appends the texts not listed yet.
fn add_new(list: &mut Vec<String>, texts: Vec<String>) {
    for text in texts {
        if !list.contains(&text) {
            list.push(text);
        }
    }
}
