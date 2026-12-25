//! What is hidden of the addresses, and what stays.

use ip_render::ImageLoadError;

use super::{picture_not_loaded, words};

mod spaces;

fn told(source: &str, reason: &str) -> String {
    picture_not_loaded(&ImageLoadError {
        source: source.to_owned(),
        reason: reason.to_owned(),
    })
}

fn written(source: &str) -> String {
    let line = told(source, "why");
    let line = line.strip_prefix("picture not loaded: ");
    line.and_then(|l| l.strip_suffix(": why"))
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn an_address_loses_its_user_its_query_and_its_fragment() {
    for (source, expected) in [
        ("http://u:pw@cam/a.png?token=abc", "http://cam/a.png?***"),
        ("HTTPS://u@cam:81/a.png#key", "HTTPS://cam:81/a.png#***"),
        // No telling a password with `?` or `/` from an `@` further on.
        ("http://cam?token=a@b", "http://***"),
        ("rtsp://u:p@ss@10.0.0.2/live", "rtsp://10.0.0.2/live"),
        ("http://[::1]:80/a@2x.png", "http://***"),
        ("http://[::1]/a@2x.png", "http://***"),
        ("http://cam/a@2x.png", "http://***"),
        ("http://[::1]/a.png", "http://[::1]/a.png"),
        // Written without a scheme, as only a file edited by hand can have it.
        ("u:pw@cam/a.png", "cam/a.png"),
        ("cam/a.png?token=abc", "cam/a.png?***"),
    ] {
        assert_eq!(written(source), expected, "{source}");
    }
}

#[test]
fn a_password_that_was_not_escaped_is_not_written_in_part() {
    for source in [
        "http://admin:pa#ss@cam/a.png",
        "http://admin:pa?ss@cam/a.png",
        "http://admin:12/34@cam/a.png",
        "http://admin:p@ss/w@cam/a.png",
    ] {
        assert_eq!(written(source), "http://***", "{source}");
    }
    // Spaces too, after what reads as a port or a path.
    for message in [
        "http://admin:12/34 56@cam/x",
        "http://admin:p/w secret x@cam",
    ] {
        assert_eq!(words(message), "http://***", "{message}");
    }
    let plain = "http://cam:8080/a b";
    assert_eq!(words(plain), plain);
}

#[test]
fn every_address_of_a_message_loses_its_secrets() {
    for (message, expected) in [
        // Several in one word.
        ("http://a/x,http://u:pw@b/y", "http://a/x,http://b/y"),
        (
            "http://a/x?t=abc;rtsp://u:pw@b/y",
            "http://a/x?***;rtsp://b/y",
        ),
        // Over lines and tabs, which stay.
        (
            "one\nhttp://u:pw@a/x\tat\r\nhttp://b/y?t=abc\n",
            "one\nhttp://a/x\tat\r\nhttp://b/y?***\n",
        ),
        // Between quotes and brackets.
        (
            "bad uri \"http://u:pw@a/x?t=abc\".",
            "bad uri \"http://a/x?***\".",
        ),
        (
            "(http://u:pw@a), {https://k:s@b}",
            "(http://a), {https://b}",
        ),
        ("[http://[::1]:80],", "[http://[::1]:80],"),
        // No telling where the first ends: nothing of the word is written.
        ("see http://h/http://u:pw@b", "see http://***"),
        ("http://h?next=http://u:pw@b", "http://***"),
        // A password with spaces, of any kind, or over two lines.
        ("http://admin:pa ss@cam", "http://***@cam"),
        ("http://admin:pa ss@cam/x", "http://***@cam/x"),
        ("http://admin:pa\u{a0}ss@cam/x", "http://***@cam/x"),
        (
            "http://admin:12 34@cam/x?t=1 lost",
            "http://***@cam/x?*** lost",
        ),
        ("http://user:1234\nsegreto@cam/x", "http://***@cam/x"),
        ("http://admin:(); secret@cam", "http://***@cam"),
        ("http://tok/en@cam/x", "http://***"),
        // Cut before the `@`: what reads as a port is none.
        ("http://admin:pa ss", "http://*** ss"),
        (r"http:\/\/u:pw@cam\/a", r"http:\/\/cam\/a"),
        // With no scheme.
        ("no u:pw@cam/a.png here", "no cam/a.png here"),
        ("(user@cam) refused", "(cam) refused"),
        ("user@cam/a.png#tok", "cam/a.png#***"),
        ("at cam/a.png?token=abc.", "at cam/a.png?***."),
        ("//u:pw@cam/a?t=1", "//cam/a?***"),
    ] {
        assert_eq!(words(message), expected, "{message:?}");
    }
}

#[test]
fn the_path_of_a_file_stays_whole() {
    for path in [
        r"C:\panel\pictures #1\me@home.png",
        "D:/a?b.png",
        "/home/me/cover#2.png",
        r"\\server\share\a.png",
        "..\\up.png",
        "photo@2x.png",
    ] {
        assert_eq!(written(path), path);
    }
}

#[test]
fn what_went_wrong_does_not_repeat_the_secrets() {
    let source = "http://u:pw@cam/a.png?token=abc";
    let reason = format!("bad uri: {source} is missing host");
    let line = told(source, &reason);
    assert!(!line.contains("pw") && !line.contains("abc"), "{line}");
    assert!(line.ends_with("is missing host"), "{line}");
    // Another address, as of a redirection.
    let line = told("http://cam/a.png", "to https://k:s3@cdn/b?sig=xyz failed");
    assert!(line.ends_with("to https://cdn/b?*** failed"), "{line}");
}

#[test]
fn what_is_no_address_stays_whole_in_a_message() {
    for message in [
        "file:///C:/pics/a#1.png",
        "cannot open file:///C:/pics/me@2x.png now",
        r"C:\pics\me@home.png is missing",
        "/home/me@x/cover#2.png",
        "pics/me@2x.png and photo@2x.png",
        r"\\server\share\a.png",
        "why? because",
        "no //comment here",
    ] {
        assert_eq!(words(message), message);
    }
}
