//! Profiles bound to a program: which are shown for the program in the foreground
//! (`ForegroundAppMonitor`). Reading the foreground program belongs to the platform.

use ip_dotnet::to_upper;
use ip_model::{Guid, Profile, Settings};

/// The two switches of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgramRules {
    /// Profiles bound to a program appear with it (`ProgramSpecificPanelsEnabled`).
    pub enabled: bool,
    /// And the others are then hidden.
    pub hide_others: bool,
}

impl From<&Settings> for ProgramRules {
    fn from(settings: &Settings) -> Self {
        Self {
            enabled: settings.program_specific_panels_enabled,
            hide_others: settings.hide_other_profiles_when_program_specific_shown,
        }
    }
}

/// A process name as compared: trimmed, without `.exe`.
fn bare(name: &str) -> &str {
    let name = name.trim();
    let cut = name.len().checked_sub(4);
    match cut.and_then(|at| name.split_at_checked(at)) {
        Some((start, end)) if end.eq_ignore_ascii_case(".exe") => start,
        _ => name,
    }
}

/// `StringComparison.OrdinalIgnoreCase`.
fn same(one: &str, two: &str) -> bool {
    to_upper(one, "") == to_upper(two, "")
}

/// The names of the profile, `None` if it is bound to no program.
fn triggers(profile: &Profile) -> Option<&str> {
    let names = profile.trigger_process_names.as_deref();
    names.filter(|names| !names.trim().is_empty())
}

fn starts_with_program(profile: &Profile, program: &str) -> bool {
    let names = triggers(profile)
        .into_iter()
        .flat_map(|names| names.split(','));
    let mut names = names.map(str::trim).filter(|name| !name.is_empty());
    names.any(|name| same(bare(name), program))
}

/// The profiles whose windows should be open. `foreground` is the name of the process of
/// the window in front, `None` if it cannot be told.
pub fn visible_profiles(
    profiles: &[Profile],
    foreground: Option<&str>,
    rules: ProgramRules,
) -> Vec<Guid> {
    let active = || profiles.iter().filter(|profile| profile.active);
    if !rules.enabled {
        return active().map(|profile| profile.guid).collect();
    }
    let program = foreground.filter(|name| !name.trim().is_empty()).map(bare);
    let matches =
        |profile: &Profile| program.is_some_and(|program| starts_with_program(profile, program));
    let matched = active().any(matches);
    let shown = |profile: &&Profile| {
        let always = triggers(profile).is_none();
        match (matched, rules.hide_others) {
            (false, _) => always,
            (true, true) => matches(profile),
            (true, false) => always || matches(profile),
        }
    };
    active().filter(shown).map(|profile| profile.guid).collect()
}
