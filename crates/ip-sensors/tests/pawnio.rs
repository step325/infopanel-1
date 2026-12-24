//! PawnIO detection: the version logic.

#![allow(clippy::unwrap_used)]

use ip_sensors::pawnio::{DOWNLOAD_PAGE, Status, Version};

struct Row<'a> {
    text: &'a str,
    installed: bool,
    outdated: bool,
    message: &'a str,
}

fn oracle() -> Vec<Row<'static>> {
    include_str!("data/pawnio_versions.tsv")
        .split_terminator('\n')
        .map(|row| {
            let mut fields = row.rsplitn(4, '\t');
            let message = fields.next().unwrap();
            let outdated = fields.next().unwrap() == "True";
            let installed = fields.next().unwrap() == "True";
            let text = fields.next().unwrap();
            Row {
                text,
                installed,
                outdated,
                message,
            }
        })
        .collect()
}

/// Versions written with fewer than four parts where the C# answers "outdated" only
/// because a missing part counts as -1: corrected here (document 04, 3.4).
const CORRECTED: [(&str, &str); 1] = [("2.0.0", "Installed (v2.0.0)")];
const CORRECTED_SHORT: [(&str, &str); 2] =
    [("2.0", "Installed (v2.0)"), ("2.-0", "Installed (v2.0)")];

/// Observed: `Version.TryParse`, the comparison and the message of the C#.
#[test]
fn detection_matches_csharp_except_for_missing_parts() {
    let rows = oracle();
    assert!(rows.len() > 20);
    for row in rows {
        let status = Status::from_display_version(Some(row.text));
        let corrected = CORRECTED.iter().chain(&CORRECTED_SHORT);
        if let Some((_, message)) = corrected.into_iter().find(|(text, _)| *text == row.text) {
            assert!(row.outdated, "{:?}: the oracle no longer differs", row.text);
            assert_eq!(status.to_string(), *message);
            continue;
        }
        assert_eq!(status.is_installed(), row.installed, "{:?}", row.text);
        assert_eq!(status.needs_update(), row.outdated, "{:?}", row.text);
        assert_eq!(status.to_string(), row.message, "{:?}", row.text);
    }
}

#[test]
fn no_registry_value_means_not_installed() {
    let status = Status::from_display_version(None);
    assert_eq!(status, Status::NotInstalled);
    assert_eq!(status.to_string(), "Not installed");
}

#[test]
fn missing_parts_count_as_zero() {
    let two = Version::parse("2.0").unwrap();
    assert!(!two.is_older_than(&Version::parse("2.0.0.0").unwrap()));
    assert!(two.is_older_than(&Version::parse("2.0.0.1").unwrap()));
}

#[test]
fn the_driver_is_fetched_from_its_own_site() {
    assert_eq!(DOWNLOAD_PAGE, "https://pawnio.eu/");
}
