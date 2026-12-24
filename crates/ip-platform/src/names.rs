//! The names of the monitors as the user reads them (`DisplayNameHelper.cs` and
//! `ProfilesViewModel.cs:32-41`, `:73-74`).

use crate::{Monitor, Rect};

/// Gives each monitor the name it declares, from pairs of system name and declared
/// name: blanks trimmed, system names compared without case, the first name kept.
pub fn apply_friendly_names(monitors: &mut [Monitor], found: &[(String, String)]) {
    for monitor in monitors {
        monitor.friendly_name = found
            .iter()
            .map(|(system, declared)| (system.trim(), declared.trim()))
            .find(|(system, declared)| {
                !declared.is_empty() && system.eq_ignore_ascii_case(&monitor.device_name)
            })
            .map(|(_, declared)| declared.to_owned());
    }
}

/// The text of a UTF-16 buffer of Windows, up to its first NUL.
pub fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&unit| unit == 0);
    String::from_utf16_lossy(&buffer[..end.unwrap_or(buffer.len())])
}

/// The monitors in the order the list of the user shows them: the primary one first,
/// then by system name.
pub fn picker_order(monitors: &[Monitor]) -> Vec<&Monitor> {
    let mut listed: Vec<&Monitor> = monitors.iter().collect();
    listed.sort_by_key(|found| (!found.primary, found.device_name.as_str()));
    listed
}

impl Monitor {
    /// The text of the list of the user, such as
    /// `LG ULTRAWIDE  3440x1440 @ 0,0  (primary)  [DISPLAY2]`.
    pub fn label(&self) -> String {
        let system = self.device_name.rsplit('\\').next();
        let system = system.unwrap_or(&self.device_name);
        let declared = self
            .friendly_name
            .as_deref()
            .filter(|name| !name.is_empty());
        let head = declared.unwrap_or(system);
        let tail = declared.map_or_else(String::new, |_| format!("  [{system}]"));
        let primary = if self.primary { "  (primary)" } else { "" };
        let Rect {
            x,
            y,
            width,
            height,
        } = self.bounds;
        format!("{head}  {width}x{height} @ {x},{y}{primary}{tail}")
    }
}
