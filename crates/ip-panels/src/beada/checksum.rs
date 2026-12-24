//! The check value shared by the two protocols.

/// One's complement of the folded sum of the little endian 16-bit words; an odd
/// last byte counts as a word with a zero high byte.
pub(super) fn checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = data.chunks(2).fold(0, |sum, pair| {
        let high = pair.get(1).copied().unwrap_or(0);
        sum.wrapping_add(u32::from(u16::from_le_bytes([pair[0], high])))
    });
    sum = (sum >> 16) + (sum & 0xFFFF);
    sum += sum >> 16;
    !(sum as u16)
}
