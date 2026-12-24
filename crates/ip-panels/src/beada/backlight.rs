//! The brightness byte of `SetBacklight`.

/// The byte for `percent`, limited to 100. `PanelLink` version 1 panels take it
/// mapped onto 25..=100 and truncated (`BeadaPanelDeviceTask.cs:180`).
#[must_use]
pub fn backlight_level(panel_link_version: u8, percent: u8) -> u8 {
    let percent = percent.min(100);
    if panel_link_version != 1 {
        return percent;
    }
    // At most 100, so the cast keeps it whole.
    (f64::from(percent) / 100.0 * 75.0 + 25.0) as u8
}
