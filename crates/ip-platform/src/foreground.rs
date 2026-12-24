//! What the profiles bound to a program need from the system (`ForegroundAppMonitor.cs`):
//! every [`POLL_INTERVAL`] the program asks for [`foreground_process`]. Which profiles
//! are then shown is one rule, `ip_editor::visible_profiles`.

use std::time::Duration;

use ip_dotnet::to_upper;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// How often the foreground program is looked at (`ForegroundAppMonitor.cs:20`).
pub const POLL_INTERVAL: Duration = Duration::from_millis(800);

/// The text as `StringComparison.OrdinalIgnoreCase` compares it.
fn folded(text: &str) -> String {
    // The invariant culture maps one character to one, as an ordinal comparison does.
    to_upper(text, "")
}

/// `Path.GetFileNameWithoutExtension`, for a path as Windows writes it.
pub fn process_name(image_path: &str) -> &str {
    let file = image_path.rsplit(['\\', '/', ':']).next();
    let file = file.unwrap_or(image_path);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

/// The names as the picker lists them (`ProcessPickerControl.xaml.cs`): without blank
/// ones, each once whatever its case, in order without case.
pub fn picker_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut listed: Vec<(String, String)> = names
        .into_iter()
        .filter(|name| !name.trim().is_empty())
        .map(|name| (folded(&name), name))
        .collect();
    // Stable, so the first spelling of a name stays the one kept.
    listed.sort_by(|a, b| a.0.cmp(&b.0));
    listed.dedup_by(|later, first| later.0 == first.0);
    listed.into_iter().map(|(_, name)| name).collect()
}

/// The name of the program whose window is in front, without extension. `None` when it
/// cannot be told, and always elsewhere than on Windows.
pub fn foreground_process() -> Option<String> {
    #[cfg(windows)]
    {
        windows::foreground()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The names of the running processes for the picker, this one excluded. Empty when
/// they cannot be listed, and always elsewhere than on Windows.
pub fn running_processes() -> Vec<String> {
    #[cfg(windows)]
    {
        picker_names(windows::running())
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
