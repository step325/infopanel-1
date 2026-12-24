//! Answers that cannot be used, and the address and credentials of the source.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web.rs"]
mod samples;

use ip_sensors::libre::web::{WebError, WebPage, WebSource};
use samples::{BASIC, CURRENT, OLDEST, readings};

/// Up to 0.9.4 the numbers are only the ones of the window, converted to its units. The
/// sample is the real shape, which does not say which version it is.
#[test]
fn a_version_without_raw_values_is_refused_as_too_old() {
    let got = WebPage::parse(OLDEST);

    assert_eq!(
        got.unwrap_err(),
        WebError::TooOld("0.9.4 or earlier".to_owned())
    );
}

#[test]
fn an_answer_that_is_not_the_tree_of_sensors_is_refused() {
    let nameless = r#"{"Version":"0.9.7","Children":[{"SensorId":"/a/load/0","RawValue":1}]}"#;
    let cut = &CURRENT[..CURRENT.len() / 2];
    for body in [
        "",
        "<html></html>",
        "[]",
        "{}",
        r#"{"Children":[]}"#,
        r#"{"Version":"0.9.7"}"#,
        r#"{"Children":[{"Text":"a tree of something else","Children":[]}]}"#,
        nameless,
        cut,
    ] {
        let got = WebPage::parse(body);

        assert!(matches!(got, Err(WebError::Format(_))), "{body}: {got:?}");
    }
}

/// As the C# dictionary: a repeated identifier keeps its place and the last sensor.
#[test]
fn a_repeated_identifier_is_one_sensor() {
    let sensor = |name: &str, value: u8| {
        format!(r#"{{"Text":"{name}","SensorId":"/a/load/0","Type":"Load","RawValue":{value}}}"#)
    };
    let body = format!(
        r#"{{"Version":"0.9.7","Children":[{{"HardwareId":"/a","Children":[{},{}]}}]}}"#,
        sensor("first", 1),
        sensor("second", 2)
    );

    let got = readings(&body);

    assert_eq!(got.len(), 1);
    assert_eq!((&*got[0].1.name, got[0].1.now()), ("second", Some(2.0)));
}

#[test]
fn the_default_source_is_the_web_server_of_the_same_pc() {
    assert_eq!(
        WebSource::default().url(),
        "http://127.0.0.1:8085/data.json"
    );
    let other = WebSource::new("::1", 9000).unwrap();
    assert_eq!(other.url(), "http://[::1]:9000/data.json");
}

#[test]
fn an_address_that_is_not_a_host_and_a_port_is_refused() {
    for (host, port) in [
        ("", 8085),
        ("a/b", 8085),
        ("u@h", 8085),
        ("a b", 1),
        ("h", 0),
    ] {
        let got = WebSource::new(host, port);

        assert!(
            matches!(got, Err(WebError::InvalidAddress)),
            "{host}:{port}"
        );
    }
}

/// HttpListener splits at the first colon and reads Latin-1.
#[test]
fn credentials_that_cannot_reach_the_server_are_refused() {
    for (user, password) in [("a:b", "x"), ("a", "€"), ("ł", "x")] {
        let got = WebSource::default().with_credentials(user, password);

        assert_eq!(got.unwrap_err(), WebError::UnsendableCredentials);
    }
}

#[test]
fn the_password_is_never_printed() {
    let row = BASIC.lines().next().unwrap();
    let header = row.split('\t').nth(2).unwrap();
    let source = WebSource::default()
        .with_credentials("admin", "s3cret")
        .unwrap();

    let printed = format!("{source:?}");

    assert!(!printed.contains("s3cret"), "{printed}");
    assert!(!printed.contains(&header[6..]), "{printed}");
}

/// The one line of the settings: `host`, `host:port` or `[address]:port`.
#[test]
fn an_address_is_read_as_host_and_port() {
    let url = |written: &str| WebSource::from_address(written).map(|s| s.url().to_owned());
    assert_eq!(url(""), Ok(WebSource::default().url().to_owned()));
    assert_eq!(url(" nas "), Ok("http://nas:8085/data.json".to_owned()));
    assert_eq!(
        url("10.0.0.2:9000"),
        Ok("http://10.0.0.2:9000/data.json".to_owned())
    );
    assert_eq!(url("::1"), Ok("http://[::1]:8085/data.json".to_owned()));
    assert_eq!(
        url("[::1]:9000"),
        Ok("http://[::1]:9000/data.json".to_owned())
    );
    for refused in [
        "nas:",
        "nas:0",
        "nas:70000",
        "http://nas",
        "me:pw@nas",
        "[::1]x",
    ] {
        assert_eq!(url(refused), Err(WebError::InvalidAddress), "{refused}");
    }
}
