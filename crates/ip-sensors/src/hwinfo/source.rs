//! What the reader needs from the operating system.

use thiserror::Error;

/// A shared memory opened for reading, which HWiNFO may be writing meanwhile.
pub trait Memory {
    /// A copy of the first `len` bytes, or of all of them if the memory is shorter.
    fn copy(&self, len: usize) -> Vec<u8>;
}

/// Why the memory of a connection cannot be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum OpenError {
    /// HWiNFO is not running, or has no such remote connection.
    #[error("the HWiNFO shared memory does not exist")]
    Missing,
    /// The system refused, with this Windows error code (5: access denied).
    #[error("the HWiNFO shared memory cannot be opened (Windows error {0})")]
    Failed(u32),
}

/// Where the HWiNFO memories of this PC and of the remote ones come from.
pub trait MemorySource {
    /// An opened memory. It is dropped as soon as it has been copied.
    type Memory: Memory;

    /// Opens the memory of a connection: [`crate::HwInfoKey::LOCAL`], or 1, 2, ... for
    /// remote PCs. It only opens: it never creates the object.
    fn open(&mut self, remote: i32) -> Result<Self::Memory, OpenError>;

    /// ANSI code page of the strings (`GetACP` on Windows).
    fn code_page_number(&self) -> u32 {
        1252
    }

    /// Names of this PC that a diagnostic sample must not carry.
    fn private_names(&self) -> Vec<String> {
        Vec::new()
    }
}
