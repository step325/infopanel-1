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
