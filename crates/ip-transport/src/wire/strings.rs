//! The vendor and product strings of a disk, as each system gives them.

use crate::ScsiDescriptor;

fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_owned()
}

/// `STORAGE_PROPERTY_QUERY` for the device property, with the standard query.
#[must_use]
pub const fn storage_query() -> [u8; 12] {
    [0; 12]
}

/// The strings of a `STORAGE_DEVICE_DESCRIPTOR`, at the offsets of its bytes 12
/// and 16 (`ScsiPanelDevice.cs`); a zero offset is no string.
#[must_use]
pub fn parse_descriptor(descriptor: &[u8]) -> ScsiDescriptor {
    let at = |index: usize| {
        let offset = descriptor.get(index..index + 4);
        let offset = offset
            .and_then(|b| b.try_into().ok())
            .map(u32::from_le_bytes);
        let offset = offset.unwrap_or_default() as usize;
        let string = descriptor.get(offset..).filter(|_| offset > 0);
        string.map(text).unwrap_or_default()
    };
    ScsiDescriptor {
        vendor: at(12),
        product: at(16),
    }
}

/// The standard `INQUIRY` of 36 bytes, which only reads.
#[must_use]
pub const fn inquiry() -> [u8; 6] {
    [0x12, 0, 0, 0, 36, 0]
}

/// Vendor (bytes 8 to 15) and product (16 to 31) of an `INQUIRY` answer.
#[must_use]
pub fn parse_inquiry(reply: &[u8]) -> ScsiDescriptor {
    let field = |from: usize, to: usize| reply.get(from..to).map(text).unwrap_or_default();
    ScsiDescriptor {
        vendor: field(8, 16),
        product: field(16, 32),
    }
}
