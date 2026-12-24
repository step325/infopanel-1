//! The table written by tools/oracle/hotkeys and the hotkeys of the tests.

#![allow(dead_code, clippy::unwrap_used)]

use ip_model::{HotkeyBinding, Listed, Shortcut, StopwatchHotkeys};

const TABLE: &str = include_str!("../data/hotkeys.tsv");

/// The rows of one kind, without the kind.
pub fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    TABLE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == kind)
        .map(|cells| cells[1..].to_vec())
        .collect()
}

/// A binding of a Turing panel named `panel`.
pub fn binding(modifiers: &str, name: &str) -> Listed<HotkeyBinding> {
    Listed::Known(HotkeyBinding {
        modifier_keys: modifiers.to_owned(),
        key: name.to_owned(),
        device_type: "Turing".to_owned(),
        device_id: "panel".to_owned(),
        ..HotkeyBinding::default()
    })
}

pub fn stopwatch(start: (&str, &str), stop: (&str, &str), reset: (&str, &str)) -> StopwatchHotkeys {
    let shortcut = |(modifiers, name): (&str, &str)| Shortcut {
        modifiers: modifiers.to_owned(),
        key: name.to_owned(),
    };
    StopwatchHotkeys {
        start: shortcut(start),
        stop: shortcut(stop),
        reset: shortcut(reset),
    }
}
