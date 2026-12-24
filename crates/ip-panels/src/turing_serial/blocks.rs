//! Revisions C and E take everything in blocks of 250 bytes: 249 of the message
//! and one of padding. A message always starts a block.

use super::talk::Talk;
use crate::PanelError;

const BLOCK: usize = 250;
const USED: usize = BLOCK - 1;
/// The blocks that fit in the 64 KiB of the Linux port.
const GROUPED: usize = 64 * 1024 / BLOCK;

/// Messages cut into blocks, ready to leave.
#[derive(Default)]
pub(super) struct Blocks(Vec<u8>);

impl Blocks {
    /// Adds a message, filling its last block with `pad`.
    pub fn push(&mut self, message: &[u8], pad: u8) {
        for part in message.chunks(USED) {
            let end = self.0.len() + BLOCK;
            self.0.extend_from_slice(part);
            self.0.resize(end, pad);
        }
    }

    pub fn one(message: &[u8]) -> Self {
        let mut blocks = Self::default();
        blocks.push(message, 0);
        blocks
    }

    /// One write per block, as the DLL does, or per group of blocks.
    pub fn send(&self, grouped: bool, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        let blocks = if grouped { GROUPED } else { 1 };
        for write in self.0.chunks(blocks * BLOCK) {
            talk.send(write)?;
        }
        Ok(())
    }
}
