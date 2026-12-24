//! The monitor of a profile. The tables are observed (tools/oracle/monitors); what the
//! window does when its monitor comes back is our fix, noted in the test.

#![allow(clippy::unwrap_used)]

mod common;

use common::{layout, monitor, number, rows};
use ip_model::{Profile, TargetWindow};
use ip_platform::{
    Placement, choose, current_entry, fill, monitor_at, pick, place, primary, remember,
};

fn index(monitors: &[ip_platform::Monitor], found: Option<&ip_platform::Monitor>) -> i32 {
    found.map_or(-1, |found| {
        monitors.iter().position(|m| m == found).unwrap() as i32
    })
}

fn target(name: Option<&str>, width: i32, height: i32) -> TargetWindow {
    TargetWindow {
        width,
        height,
        device_name: name.map(str::to_owned),
        ..TargetWindow::default()
    }
}

#[test]
fn the_monitor_of_a_profile_is_the_one_the_original_picks() {
    for row in rows("choose") {
        let monitors = layout(row[0]);
        let (width, height) = (number(row[2]), number(row[3]));
        let saved = match row[1] {
            "none" => None,
            "null" => Some(target(None, width, height)),
            name => Some(target(Some(name), width, height)),
        };
        let strict = row[4] == "1";
        let found = choose(&monitors, saved.as_ref(), strict);
        assert_eq!(index(&monitors, found), number(row[5]), "{row:?}");

        let profile = Profile {
            target_window: saved,
            strict_window_matching: strict,
            window_x: 30,
            window_y: -7,
            ..Profile::default()
        };
        let expected = match number(row[5]) {
            -1 => Placement::Hidden,
            _ => Placement::At {
                x: number(row[6]),
                y: number(row[7]),
            },
        };
        assert_eq!(place(&monitors, &profile), expected, "{row:?}");
    }
}

/// Ours: the original moves a hidden window when its monitor returns but never shows it
/// again (`DisplayWindow.xaml.cs:859-871`). Here the answer alone says whether to show.
#[test]
fn a_window_hidden_for_lack_of_its_monitor_is_placed_again_when_it_returns() {
    let both = [
        monitor("A", 0, 0, 1920, 1080),
        monitor("B", 1920, 0, 800, 480),
    ];
    let profile = Profile {
        target_window: Some(target(Some("B"), 800, 480)),
        strict_window_matching: true,
        window_x: 5,
        ..Profile::default()
    };
    let shown = Placement::At { x: 1925, y: 0 };
    assert_eq!(place(&both, &profile), shown);
    assert_eq!(place(&both[..1], &profile), Placement::Hidden);
    assert_eq!(place(&both, &profile), shown);
}

#[test]
fn the_monitor_under_a_window_is_the_one_the_original_finds() {
    for row in rows("at") {
        let monitors = layout(row[0]);
        let (x, y) = (number(row[1]), number(row[2]));
        let found = monitor_at(&monitors, x, y);
        assert_eq!(index(&monitors, found), number(row[3]), "{row:?}");

        let mut profile = Profile::default();
        assert_eq!(remember(&mut profile, &monitors, x, y), found.is_some());
        if let Some(found) = found {
            assert_eq!(profile.window_x, number(row[4]), "{row:?}");
            assert_eq!(profile.window_y, number(row[5]), "{row:?}");
            assert_eq!(profile.target_window, Some(found.target_window()));
        }
    }
}

#[test]
fn what_is_remembered_after_a_drag_puts_the_window_back() {
    let monitors = layout("three");
    let mut profile = Profile::default();
    assert!(remember(&mut profile, &monitors, -700, 400));
    let back = Placement::At { x: -700, y: 400 };
    assert_eq!(place(&monitors, &profile), back);
}

#[test]
fn nothing_is_remembered_without_monitors() {
    let mut profile = Profile {
        window_x: 12,
        ..Profile::default()
    };
    assert!(!remember(&mut profile, &[], 0, 0));
    assert_eq!(profile.window_x, 12);
    assert_eq!(profile.target_window, None);
}

#[test]
fn the_primary_monitor_is_the_one_marked_so() {
    let monitors = layout("primary-second");
    assert_eq!(primary(&monitors), Some(&monitors[1]));
    assert_eq!(primary(&[]), None);
}

/// The saved monitor of a row of the picker tables: name, x, y, width, height.
fn saved(cells: &[&str]) -> Option<TargetWindow> {
    let name = match cells[0] {
        "none" => return None,
        "null" => None,
        name => Some(name),
    };
    let [x, y, width, height] = [1, 2, 3, 4].map(|at| number(cells[at]));
    Some(TargetWindow {
        x,
        y,
        ..target(name, width, height)
    })
}

#[test]
fn the_entry_of_the_picker_for_a_profile_is_that_of_the_original() {
    for row in rows("current") {
        let monitors = layout(row[0]);
        let found = current_entry(&monitors, saved(&row[1..6]).as_ref());
        assert_eq!(index(&monitors, found), number(row[6]), "{row:?}");
    }
}

#[test]
fn choosing_an_entry_of_the_picker_writes_what_the_original_writes() {
    for row in rows("pick") {
        let monitors = layout(row[0]);
        let chosen = &monitors[number(row[6]) as usize];
        let before = saved(&row[1..6]);
        let mut profile = Profile {
            target_window: before.clone(),
            window_x: 30,
            window_y: -7,
            ..Profile::default()
        };
        let changed = number(row[7]) == 1;
        assert_eq!(pick(&mut profile, chosen), changed, "{row:?}");
        assert_eq!(profile.window_x, number(row[8]), "{row:?}");
        assert_eq!(profile.window_y, number(row[9]), "{row:?}");
        let expected = if changed {
            Some(chosen.target_window())
        } else {
            before
        };
        assert_eq!(profile.target_window, expected, "{row:?}");
    }
}

/// "Fill screen" (`DisplayWindow.xaml.cs:596-609`), from reading it: the size is that of
/// the monitor under the corner of the window, and the saved monitor is not touched.
#[test]
fn filling_the_screen_takes_the_monitor_under_the_corner_of_the_window() {
    let monitors = [
        monitor("A", 0, 0, 1920, 1080),
        monitor("B", 1920, 0, 800, 480),
    ];
    let mut profile = Profile {
        target_window: Some(target(Some("A"), 1920, 1080)),
        window_x: 2000,
        window_y: 7,
        ..Profile::default()
    };
    let saved = profile.target_window.clone();
    assert!(fill(&mut profile, &monitors));
    assert_eq!((profile.window_x, profile.window_y), (0, 0));
    assert_eq!((profile.width, profile.height), (800, 480));
    assert_eq!(profile.target_window, saved);
    assert!(!fill(&mut profile, &[]));
    assert_eq!(profile.width, 800);
}
