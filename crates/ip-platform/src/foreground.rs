//! The profiles bound to a program (`ForegroundAppMonitor.cs`): every [`POLL_INTERVAL`]
//! the program asks for [`foreground_process`] and shows [`shown_profiles`].

use std::time::Duration;

use ip_dotnet::to_upper;
use ip_model::{Guid, Profile};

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

/// The name without `.exe`, ready to be compared.
fn plain(name: &str) -> String {
    let name = folded(name.trim());
    name.strip_suffix(".EXE").map(str::to_owned).unwrap_or(name)
}

fn bound(profile: &Profile) -> Option<&str> {
    let names = profile.trigger_process_names.as_deref()?;
    Some(names).filter(|names| !names.trim().is_empty())
}

fn matches(profile: &Profile, foreground: &str) -> bool {
    bound(profile).is_some_and(|names| {
        let names = names.split(',').filter(|name| !name.trim().is_empty());
        names.map(plain).any(|name| name == foreground)
    })
}

/// The profiles whose window is to be open, in the order of the list. `by_program` and
/// `hide_others` are the settings `ProgramSpecificPanelsEnabled` and
/// `HideOtherProfilesWhenProgramSpecificShown`; `foreground` is the program in front.
///
/// With `by_program` off every active profile is shown. A profile bound to a program is
/// shown only while it is in front.
pub fn shown_profiles(
    profiles: &[Profile],
    by_program: bool,
    hide_others: bool,
    foreground: Option<&str>,
) -> Vec<Guid> {
    let front = foreground.filter(|name| !name.trim().is_empty()).map(plain);
    let active = || profiles.iter().filter(|profile| profile.active);
    let is_front = |profile: &Profile| front.as_deref().is_some_and(|f| matches(profile, f));
    let found = by_program && active().any(is_front);
    active()
        .filter(|profile| {
            if !by_program {
                return true;
            }
            let always = bound(profile).is_none();
            if found && hide_others {
                is_front(profile)
            } else {
                always || is_front(profile)
            }
        })
        .map(|profile| profile.guid)
        .collect()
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
