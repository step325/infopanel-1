//! The diagnostic sample file: what the friend sends, read back on any system.
//!
//! `IPHWSM01`, code page (u32), count (u32), then for each memory: connection (i32),
//! length (u32), bytes. Little endian.

use std::fs;
use std::io::{self, Read};
use std::path::Path;

use thiserror::Error;

use super::monitor::MAX_REMOTES;
use super::{FakeSource, OpenError};

const MAGIC: &[u8; 8] = b"IPHWSM01";
/// Far above a real sample, which is a few hundred KiB for each memory.
const MAX_FILE: u64 = 128 * 1024 * 1024;

/// A sample could not be taken, written or read.
#[derive(Debug, Error)]
pub enum SampleError {
    /// The local memory could not be opened.
    #[error(transparent)]
    Open(#[from] OpenError),
    /// The file could not be read or written.
    #[error("sample file: {0}")]
    Io(#[from] io::Error),
    /// The file is not a whole sample.
    #[error("not a HWiNFO sample file")]
    Format,
}

/// Copies of the HWiNFO memories of one PC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// ANSI code page of that PC.
    pub code_page: u32,
    /// Connection and bytes of each memory, the local one first.
    pub memories: Vec<(i32, Vec<u8>)>,
}

impl Sample {
    /// Writes the sample, replacing the file.
    pub fn save(&self, path: &Path) -> Result<(), SampleError> {
        let mut out = MAGIC.to_vec();
        out.extend(self.code_page.to_le_bytes());
        out.extend((self.memories.len() as u32).to_le_bytes());
        for (remote, bytes) in &self.memories {
            out.extend(remote.to_le_bytes());
            out.extend((bytes.len() as u32).to_le_bytes());
            out.extend(bytes);
        }
        Ok(fs::write(path, out)?)
    }

    /// Reads a sample written by [`Sample::save`].
    pub fn load(path: &Path) -> Result<Self, SampleError> {
        let mut file = Vec::new();
        fs::File::open(path)?
            .take(MAX_FILE + 1)
            .read_to_end(&mut file)?;
        if file.len() as u64 > MAX_FILE {
            return Err(SampleError::Format);
        }
        Self::decode(&file).ok_or(SampleError::Format)
    }

    /// A source that plays the sample back.
    pub fn source(&self) -> FakeSource {
        let source = FakeSource::new().with_code_page(self.code_page);
        for (remote, bytes) in &self.memories {
            source.set(*remote, bytes.clone());
        }
        source
    }

    fn decode(file: &[u8]) -> Option<Self> {
        let mut rest = file.strip_prefix(MAGIC)?;
        let code_page = u32::from_le_bytes(take(&mut rest)?);
        let count = u32::from_le_bytes(take(&mut rest)?);
        if count > MAX_REMOTES as u32 + 1 {
            return None;
        }
        let mut memories = Vec::new();
        for _ in 0..count {
            let remote = i32::from_le_bytes(take(&mut rest)?);
            let len = u32::from_le_bytes(take(&mut rest)?) as usize;
            let (bytes, tail) = rest.split_at_checked(len)?;
            memories.push((remote, bytes.to_vec()));
            rest = tail;
        }
        rest.is_empty().then_some(Self {
            code_page,
            memories,
        })
    }
}

fn take<const N: usize>(rest: &mut &[u8]) -> Option<[u8; N]> {
    let (head, tail) = rest.split_first_chunk::<N>()?;
    *rest = tail;
    Some(*head)
}
