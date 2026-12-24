//! Recognition of a saved panel (`BeadaPanelDevice.IsMatching`).

/// Whether the panel found is the saved one. Location, port and model are in the
/// C# rules too, but none of them changes the outcome: what is left is the serial
/// number as the end of the saved identifier, or the same identifier.
#[must_use]
pub fn matches_saved(saved_id: &str, device_id: &str, serial_number: &str) -> bool {
    let by_serial = !serial_number.is_empty() && saved_id.ends_with(serial_number);
    by_serial || saved_id == device_id
}
