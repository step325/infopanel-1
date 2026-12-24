use ip_model::Guid;

use crate::StoreError;

/// A new random identifier, as `Guid.NewGuid` makes them (version 4).
pub fn new_guid() -> Result<Guid, StoreError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(StoreError::Random)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Ok(Guid::from_bytes(bytes))
}
