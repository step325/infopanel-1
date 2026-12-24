//! A source made of bytes held in the program, for tests and for developing on Linux.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{Memory, MemorySource, OpenError, demo};
use crate::HwInfoKey;

#[derive(Debug, Default)]
struct State {
    memories: BTreeMap<i32, Vec<u8>>,
    refused: BTreeMap<i32, u32>,
}

/// Memories that can be changed at will. Clones share them, so one clone can play
/// HWiNFO while another is being read.
#[derive(Debug, Clone, Default)]
pub struct FakeSource {
    state: Arc<Mutex<State>>,
    code_page: Option<u32>,
    private_names: Vec<String>,
}

/// The bytes of a [`FakeSource`] memory when it was opened.
#[derive(Debug)]
pub struct FakeMemory(Vec<u8>);

impl Memory for FakeMemory {
    fn copy(&self, len: usize) -> Vec<u8> {
        self.0[..len.min(self.0.len())].to_vec()
    }
}

impl FakeSource {
    /// A PC on which HWiNFO is not running.
    pub fn new() -> Self {
        Self::default()
    }

    /// A PC with a few sensors that never change.
    pub fn demo() -> Self {
        let source = Self::new();
        source.set(HwInfoKey::LOCAL, demo::memory());
        source
    }

    /// Reports this code page instead of 1252.
    #[must_use]
    pub fn with_code_page(mut self, number: u32) -> Self {
        self.code_page = Some(number);
        self
    }

    /// Adds a name that a diagnostic sample must not carry.
    #[must_use]
    pub fn with_private_name(mut self, name: &str) -> Self {
        self.private_names.push(name.to_owned());
        self
    }

    /// Creates or rewrites the memory of a connection.
    pub fn set(&self, remote: i32, bytes: Vec<u8>) {
        self.lock().memories.insert(remote, bytes);
    }

    /// Removes the memory of a connection, as when HWiNFO closes.
    pub fn remove(&self, remote: i32) {
        self.lock().memories.remove(&remote);
    }

    /// Makes the system refuse to open a connection with this Windows error code.
    pub fn fail(&self, remote: i32, code: u32) {
        self.lock().refused.insert(remote, code);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MemorySource for FakeSource {
    type Memory = FakeMemory;

    fn open(&mut self, remote: i32) -> Result<FakeMemory, OpenError> {
        let state = self.lock();
        if let Some(&code) = state.refused.get(&remote) {
            return Err(OpenError::Failed(code));
        }
        let bytes = state.memories.get(&remote).ok_or(OpenError::Missing)?;
        Ok(FakeMemory(bytes.clone()))
    }

    fn code_page_number(&self) -> u32 {
        self.code_page.unwrap_or(1252)
    }

    fn private_names(&self) -> Vec<String> {
        self.private_names.clone()
    }
}
