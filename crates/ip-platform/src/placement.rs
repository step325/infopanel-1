//! Which monitor the window of a profile goes to, and what is saved of where the user
//! puts it (`DisplayWindow.xaml.cs:838-872` and `:916-937`, `ScreenHelper.cs:63-99`).

use ip_model::{Profile, TargetWindow};

use crate::{Monitor, Rect, picker_order};

/// What to do with the window of a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// Put its corner here, on the virtual desktop, **and show it**, also when it was
    /// hidden: the original never shows it again.
    At {
        /// Physical pixels from the left.
        x: i32,
        /// Physical pixels from the top.
        y: i32,
    },
    /// Hide it: the profile asks for a monitor that is not there.
    Hidden,
}

/// The monitor of a profile: the one with the saved name and size; unless `strict`, else
/// the one with the name, else one of the size, else the first the system lists (which
/// need not be the primary one).
pub fn choose<'a>(
    monitors: &'a [Monitor],
    target: Option<&TargetWindow>,
    strict: bool,
) -> Option<&'a Monitor> {
    let find = |wanted: &dyn Fn(&Monitor, &TargetWindow) -> bool| {
        target.and_then(|target| monitors.iter().find(|found| wanted(found, target)))
    };
    let named = |found: &Monitor, target: &TargetWindow| {
        target.device_name.as_deref() == Some(found.device_name.as_str())
    };
    let sized = |found: &Monitor, target: &TargetWindow| {
        (found.bounds.width, found.bounds.height) == (target.width, target.height)
    };
    let exact = find(&|found, target| named(found, target) && sized(found, target));
    if strict {
        return exact;
    }
    exact
        .or_else(|| find(&named))
        .or_else(|| find(&sized))
        .or_else(|| monitors.first())
}

/// Where the window of `profile` goes with these monitors. To be asked again whenever
/// the monitors or the placement of the profile change.
pub fn place(monitors: &[Monitor], profile: &Profile) -> Placement {
    let target = profile.target_window.as_ref();
    match choose(monitors, target, profile.strict_window_matching) {
        Some(found) => Placement::At {
            x: found.bounds.x.saturating_add(profile.window_x),
            y: found.bounds.y.saturating_add(profile.window_y),
        },
        None => Placement::Hidden,
    }
}

fn contains(bounds: Rect, x: i32, y: i32) -> bool {
    let within = |at: i32, from: i32, length: i32| {
        at >= from && i64::from(at) < i64::from(from) + i64::from(length)
    };
    within(x, bounds.x, bounds.width) && within(y, bounds.y, bounds.height)
}

/// Square of the distance from a point to the center of a monitor, in whole pixels.
fn distance(bounds: Rect, x: i32, y: i32) -> i64 {
    let along = |from: i32, length: i32, at: i32| {
        let center = (2 * i64::from(from) + i64::from(length)) / 2;
        let away = center - i64::from(at);
        away.saturating_mul(away)
    };
    along(bounds.x, bounds.width, x).saturating_add(along(bounds.y, bounds.height, y))
}

/// The monitor of a window whose corner is at `x`, `y`: the one holding the point, else
/// the one with the nearest center.
pub fn monitor_at(monitors: &[Monitor], x: i32, y: i32) -> Option<&Monitor> {
    monitors
        .iter()
        .find(|found| contains(found.bounds, x, y))
        .or_else(|| {
            monitors
                .iter()
                .min_by_key(|found| distance(found.bounds, x, y))
        })
}

/// The main monitor, where the original puts a window whose position is reset.
pub fn primary(monitors: &[Monitor]) -> Option<&Monitor> {
    monitors.iter().find(|found| found.primary)
}

/// The entry of the list of the user for the saved monitor: the one with the name, without
/// regard to case, else the first listed at the saved position and size, else none
/// (`ProfilesViewModel.cs:95-104`). Not [`choose`], which places the window and may fall
/// back to a monitor the profile was never given.
pub fn current_entry<'a>(
    monitors: &'a [Monitor],
    target: Option<&TargetWindow>,
) -> Option<&'a Monitor> {
    let target = target?;
    let listed = picker_order(monitors);
    let name = target
        .device_name
        .as_deref()
        .filter(|name| !name.is_empty());
    let named = name.and_then(|name| {
        listed
            .iter()
            .find(|found| found.device_name.eq_ignore_ascii_case(name))
    });
    let at = (target.x, target.y, target.width, target.height);
    named
        .or_else(|| listed.iter().find(|found| place_of(found.bounds) == at))
        .copied()
}

fn place_of(bounds: Rect) -> (i32, i32, i32, i32) {
    (bounds.x, bounds.y, bounds.width, bounds.height)
}

/// What the choice of an entry of the list does (`ProfilesPage.xaml.cs:160-180`): as
/// [`assign`], but false, and nothing changed, when the profile has that monitor already,
/// with the same name, position and size. To be called when the user changes the entry.
pub fn pick(profile: &mut Profile, monitor: &Monitor) -> bool {
    let same = profile.target_window.as_ref().is_some_and(|saved| {
        let name = saved.device_name.as_deref();
        name.is_some_and(|name| name.eq_ignore_ascii_case(&monitor.device_name))
            && (saved.x, saved.y, saved.width, saved.height) == place_of(monitor.bounds)
    });
    if !same {
        assign(profile, monitor);
    }
    !same
}

/// Gives `profile` this monitor, with the window in its corner, also when it is the one it
/// has: what "reset position" does. For the list of the user see [`pick`].
pub fn assign(profile: &mut Profile, monitor: &Monitor) {
    profile.target_window = Some(monitor.target_window());
    profile.window_x = 0;
    profile.window_y = 0;
}

/// Saves where the user left the window, whose corner is at `x`, `y`: its monitor and
/// the position from the corner of that one. False, and nothing changed, without
/// monitors.
pub fn remember(profile: &mut Profile, monitors: &[Monitor], x: i32, y: i32) -> bool {
    let Some(found) = monitor_at(monitors, x, y) else {
        return false;
    };
    assign(profile, found);
    profile.window_x = x.saturating_sub(found.bounds.x);
    profile.window_y = y.saturating_sub(found.bounds.y);
    true
}

/// "Fill screen" (`DisplayWindow.xaml.cs:596-609`): the window of `profile` goes to the
/// corner of its saved monitor, which stays as it is, and takes the size of the monitor
/// under the corner it has now. False, and nothing changed, when it is on no monitor.
pub fn fill(profile: &mut Profile, monitors: &[Monitor]) -> bool {
    let Placement::At { x, y } = place(monitors, profile) else {
        return false;
    };
    let Some(found) = monitor_at(monitors, x, y) else {
        return false;
    };
    (profile.window_x, profile.window_y) = (0, 0);
    (profile.width, profile.height) = (found.bounds.width, found.bounds.height);
    true
}
