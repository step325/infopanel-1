//! The hotkeys: the virtual codes and modifier bits of the WPF names, both observed with
//! tools/oracle/hotkeys, and what is registered for the settings, deduced from
//! `GlobalHotkeyService.cs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod hotkey_table;

use hotkey_table::{binding, rows, stopwatch};
use ip_model::{Guid, Key, Modifiers, Shortcut, StopwatchHotkeys};
use ip_platform::{
    HotkeyAction, SkipReason, StopwatchAction, hotkey_plan, modifier_bits, virtual_key,
};

/// Observed: the 202 names of the enum, doubles included, with the code of each.
#[test]
fn every_wpf_name_has_the_code_wpf_gives_it() {
    let names = rows("key");
    assert_eq!(names.len(), 202);
    for row in names {
        let read = Key::from_xml(row[0]).unwrap_or_else(|| panic!("{row:?}"));
        let expected: u16 = row[2].parse().unwrap();
        assert_eq!(virtual_key(read), expected, "{row:?}");
    }
}

/// Observed: the sixteen sets, and the flag that stops the repetition.
#[test]
fn every_set_of_modifiers_has_the_bits_the_original_passes() {
    let sets = rows("modifiers");
    assert_eq!(sets.len(), 16);
    for row in sets {
        let read = Modifiers::from_xml(row[0]).unwrap();
        let expected: u32 = row[1].parse().unwrap();
        assert_eq!(modifier_bits(read), expected, "{row:?}");
    }
    let norepeat: u32 = rows("norepeat")[0][0].parse().unwrap();
    let plan = hotkey_plan(&[binding("Alt", "F1")], &StopwatchHotkeys::default());
    assert_eq!(plan.hotkeys[0].modifiers, 1 | norepeat);
}

#[test]
fn bindings_come_first_then_the_stopwatch_in_the_order_of_the_original() {
    let watch = stopwatch(
        ("Control", "F5"),
        ("Control", "F6"),
        ("Control Shift", "Enter"),
    );
    let plan = hotkey_plan(&[binding("Control Alt", "D1")], &watch);
    let found: Vec<(u32, u32)> = plan
        .hotkeys
        .iter()
        .map(|hotkey| (hotkey.modifiers & 0xf, hotkey.virtual_key))
        .collect();
    assert_eq!(found, [(3, 0x31), (2, 0x74), (2, 0x75), (6, 0x0d)]);
    assert_eq!(
        plan.hotkeys[0].action,
        HotkeyAction::ShowProfile {
            device_type: "Turing".to_owned(),
            device_id: "panel".to_owned(),
            profile: Guid::default(),
        }
    );
    let actions: Vec<HotkeyAction> = plan.hotkeys[1..].iter().map(|h| h.action.clone()).collect();
    let all = [
        StopwatchAction::Start,
        StopwatchAction::Stop,
        StopwatchAction::Reset,
    ];
    assert_eq!(actions, all.map(HotkeyAction::Stopwatch));
    assert!(plan.skipped.is_empty());
}

#[test]
fn what_cannot_be_registered_is_told_and_what_is_not_set_is_not() {
    let bindings = [
        binding("None", "None"),
        binding("Control", "None"),
        binding("None", "F1"),
        binding("Control", "F99"),
        binding("Ctrl", "F1"),
        binding("Control", "LineFeed"),
    ];
    let plan = hotkey_plan(&bindings, &StopwatchHotkeys::default());
    assert!(plan.hotkeys.is_empty());
    let reasons: Vec<SkipReason> = plan.skipped.iter().map(|skipped| skipped.reason).collect();
    let expected = [
        SkipReason::NoModifier,
        SkipReason::UnknownText,
        SkipReason::UnknownText,
        SkipReason::NoVirtualCode,
    ];
    assert_eq!(reasons, expected);
    let first = &plan.skipped[0];
    assert_eq!(
        (first.name.as_str(), first.modifiers.as_str()),
        ("F1", "None")
    );
    let watch = StopwatchHotkeys {
        stop: Shortcut {
            modifiers: "None".to_owned(),
            key: "F6".to_owned(),
        },
        ..StopwatchHotkeys::default()
    };
    assert_eq!(hotkey_plan(&[], &watch).skipped.len(), 1);
}

#[test]
fn the_stopwatch_actions_are_the_methods_of_the_bundled_plugin() {
    assert_eq!(ip_platform::STOPWATCH_PLUGIN_ID, "infopanel-stopwatch");
    let all = [
        StopwatchAction::Start,
        StopwatchAction::Stop,
        StopwatchAction::Reset,
    ];
    assert_eq!(all.map(StopwatchAction::method), ["Start", "Stop", "Reset"]);
}
