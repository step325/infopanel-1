//! Which profiles are shown for the program in the foreground, against the Windows
//! program run by `tools/oracle/editor-gestures`: every value here is observed.
#![allow(clippy::unwrap_used, clippy::panic)]

use ip_editor::{ProgramRules, visible_profiles};
use ip_model::{Guid, Profile, Settings};

fn profiles(list: &str) -> Vec<Profile> {
    let one = |(at, text): (usize, &str)| {
        let parts: Vec<&str> = text.split('|').collect();
        Profile {
            guid: guid(at),
            name: parts[0].to_owned(),
            active: parts[1] == "1",
            trigger_process_names: Some(parts[2].to_owned()).filter(|names| !names.is_empty()),
            ..Profile::default()
        }
    };
    list.split(';').enumerate().map(one).collect()
}

fn guid(at: usize) -> Guid {
    let text = format!("00000000-0000-0000-0000-{at:012}");
    text.parse().unwrap()
}

#[test]
fn the_profiles_shown_are_those_the_original_leaves_open() {
    let table = include_str!("data/oracle/foreground.tsv");
    for row in table
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
    {
        let all = profiles(row[0]);
        let rules = ProgramRules {
            enabled: row[1] == "1",
            hide_others: row[2] == "1",
        };
        let foreground = Some(row[3]).filter(|name| *name != "<none>");
        let shown = visible_profiles(&all, foreground, rules);
        let names: Vec<&str> = all
            .iter()
            .filter(|profile| shown.contains(&profile.guid))
            .map(|profile| profile.name.as_str())
            .collect();
        assert_eq!(names.join(","), row[4], "{row:?}");
    }
    assert_eq!(table.lines().count(), 285);
}

#[test]
fn the_rules_come_from_the_settings() {
    let mut settings = Settings::default();
    assert_eq!(
        ProgramRules::from(&settings),
        ProgramRules {
            enabled: false,
            hide_others: true
        }
    );
    settings.program_specific_panels_enabled = true;
    assert!(ProgramRules::from(&settings).enabled);
}

/// The cases that were observed with `tools/oracle/hotkeys`, which also runs
/// `ForegroundAppMonitor.cs`: names with tabs and non breaking spaces among them. The
/// table stays where that oracle writes it.
#[test]
fn the_names_with_odd_spaces_are_matched_as_the_original_matches_them() {
    let table = include_str!("../../ip-platform/tests/data/foreground.tsv");
    let plain = |cell: &str| cell.replace("\\t", "\t").replace("\\a", "\u{a0}");
    let rows: Vec<Vec<String>> = table
        .lines()
        .map(|line| line.split('\t').map(plain).collect())
        .collect();
    let all: Vec<(String, Profile)> = rows
        .iter()
        .filter(|row| row[0] == "profile")
        .enumerate()
        .map(|(at, row)| {
            let profile = Profile {
                guid: guid(at),
                active: row[2] == "1",
                trigger_process_names: Some(row[3].clone()).filter(|text| text != "\\N"),
                ..Profile::default()
            };
            (row[1].clone(), profile)
        })
        .collect();
    let only: Vec<Profile> = all.iter().map(|(_, profile)| profile.clone()).collect();
    let cases: Vec<&Vec<String>> = rows.iter().filter(|row| row[0] == "shown").collect();
    assert!(cases.len() > 40);
    for row in cases {
        let foreground = Some(row[1].as_str()).filter(|name| *name != "\\N");
        let rules = ProgramRules {
            enabled: true,
            hide_others: row[2] == "1",
        };
        let shown = visible_profiles(&only, foreground, rules);
        let names: Vec<&str> = all
            .iter()
            .filter(|(_, profile)| shown.contains(&profile.guid))
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(names.join(","), row[3], "{row:?}");
    }
}

/// Deduced: switched off, every active profile is shown
/// (`ForegroundAppMonitor.cs:152-178`); the loop of the original, still running for a
/// moment, would close those bound to a program (`:34-39`).
#[test]
fn switched_off_every_active_profile_is_shown() {
    let all = profiles("a|1|;b|1|game;c|0|");
    let rules = ProgramRules {
        enabled: false,
        hide_others: true,
    };
    let shown = visible_profiles(&all, Some("chrome"), rules);
    assert_eq!(shown, [guid(0), guid(1)]);
}
