//! The lines of the helper: what each means, its numbers and what is refused.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/libre.rs"]
mod recorded;

use ip_sensors::SensorStore;
use ip_sensors::libre::{Outcome, Session};
use recorded::{fed, line, numbers, published};

#[test]
fn hello_gives_the_library_version_and_the_elevation() {
    let mut session = Session::default();

    let outcome = session.handle(line(0), &SensorStore::new());

    let expected = Outcome::Hello {
        version: "0.9.7-pre742".into(),
        elevated: true,
    };
    assert_eq!(outcome, expected);
}

/// Observed: bits and text of each float come from the C# oracle.
#[test]
fn floats_arrive_with_the_bits_csharp_had() {
    for row in include_str!("data/libre_floats.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let bits = u32::from_str_radix(fields[0], 16).unwrap();
        let message = fields[2];
        let at: usize = message.split("[[").nth(1).unwrap()[..]
            .split(',')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let sensors: Vec<String> = (0..=at)
            .map(|i| {
                format!(r#"{{"i":{i},"hw":0,"id":"/x/{i}","name":"n","type":"Fan","index":{i}}}"#)
            })
            .collect();
        let catalog = format!(
            r#"{{"t":"catalog","gen":1,"hw":[],"s":[{}]}}"#,
            sensors.join(",")
        );

        let (_, store) = fed(&[line(0), &catalog, message]);

        let readings = published(&store);
        let expected = f64::from(f32::from_bits(bits));
        let got = numbers(&readings[0].1).now;
        assert_eq!(got.to_bits(), expected.to_bits(), "{row}");
    }
}

#[test]
fn another_protocol_version_is_refused() {
    let hello = r#"{"t":"hello","proto":2,"lhm":"x","elevated":false}"#;

    let outcome = Session::default().handle(hello, &SensorStore::new());

    assert_eq!(outcome, Outcome::Incompatible(2));
}

#[test]
fn errors_are_reported_with_their_place() {
    let store = SensorStore::new();
    let mut session = Session::default();
    session.handle(line(0), &store);

    let outcome = session.handle(line(5), &store);

    let expected = Outcome::Reported("update: Demo \"quoted\"\nfailure °C".into());
    assert_eq!(outcome, expected);
}

/// The library's messages can list every path the loader tried.
#[test]
fn a_very_long_error_is_cut() {
    let store = SensorStore::new();
    let mut session = Session::default();
    session.handle(line(0), &store);
    let long = format!(
        r#"{{"t":"error","where":"open","msg":"{}"}}"#,
        "é".repeat(5000)
    );

    let Outcome::Reported(text) = session.handle(&long, &store) else {
        panic!("not reported");
    };

    assert_eq!(text.chars().count(), 300);
    assert!(text.starts_with("open: é"));
}

#[test]
fn broken_and_unknown_lines_are_ignored() {
    let (mut session, store) = fed(&[line(0), line(1), line(2)]);
    let bad = [
        "",
        "not json",
        "[1,2]",
        r#"{"t":"mystery"}"#,
        r#"{"t":"values","gen":1}"#,
        r#"{"t":"values","gen":1,"v":[[0,"a",1,2]]}"#,
        &line(2)[..20],
    ];

    for text in bad {
        assert_eq!(session.handle(text, &store), Outcome::Ignored, "{text}");
    }

    assert_eq!(published(&store).len(), 3);
}
