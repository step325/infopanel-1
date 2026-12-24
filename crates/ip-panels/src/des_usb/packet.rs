//! The encrypted command packet.

use cbc::cipher::{Array, BlockModeEncrypt, KeyIvInit};

use super::Family;
use crate::PanelError;

/// Key and initialization vector, restarted at every packet.
const KEY: [u8; 8] = *b"slv3tuzx";
/// Bytes of the clear header; the arguments start at byte 8 of it.
const HEADER: usize = 500;
/// Encrypted bytes: the header and four of padding.
const ENCRYPTED: usize = 504;
const PACKET: usize = 512;

/// The 512 bytes of one command: header encrypted with DES-CBC, six zeros, two
/// magic bytes.
pub(crate) fn command_packet(
    family: Family,
    command: u8,
    time_ms: u32,
    args: &[u8],
) -> Result<[u8; PACKET], PanelError> {
    let mut packet = [0; PACKET];
    packet[0] = command;
    packet[2..4].copy_from_slice(&[0x1a, 0x6d]);
    packet[4..8].copy_from_slice(&time_ms.to_le_bytes());
    packet[8..HEADER]
        .get_mut(..args.len())
        .ok_or(PanelError::Message("command arguments too long"))?
        .copy_from_slice(args);
    packet[HEADER..ENCRYPTED].fill(family.padding());
    let (blocks, _) = Array::slice_as_chunks_mut(&mut packet[..ENCRYPTED]);
    cbc::Encryptor::<des::Des>::new(&KEY.into(), &KEY.into()).encrypt_blocks(blocks);
    packet[PACKET - 2..].copy_from_slice(&[0xa1, 0x1a]);
    Ok(packet)
}
