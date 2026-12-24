//! The names of servers and the ends of a path, read by `classify`. Every row but those
//! marked otherwise is what `tools/oracle/video` printed on .NET 8.

use ip_video::VideoLocation::{File, Network};
use ip_video::classify;

/// .NET checks the name of the server, or the address between brackets.
#[test]
fn server_names_observed_by_the_oracle() {
    for path in [
        "http://h_st/clip.mp4",
        "http://h-st/clip.mp4",
        "http://h\u{e9}llo/clip.mp4",
        "http://-host/clip.mp4",
        "http://host-/clip.mp4",
        "http://_host/clip.mp4",
        "http://host./clip.mp4",
        "http://999.999.999.999/clip.mp4",
        "http://[fe80::1%25eth0]/clip.mp4",
        "http://[fe80::1%3]/clip.mp4",
        "http://[::ffff:1.2.3.4]/clip.mp4",
        "rtsp://host./stream",
        "rtsp://[::1]:554/stream",
    ] {
        assert_eq!(classify(path), Some(Network), "{path:?}");
    }
    for name in [
        "a..b",
        ".host",
        "host..",
        ".",
        "..",
        "[zz]",
        "[1:2:3]",
        "[]",
        "[1.2.3.4]",
        "[v1.a]",
    ] {
        let path = format!("http://{name}/clip.mp4");
        assert_eq!(classify(&path), None, "{path:?}");
    }
    for forbidden in "<>\"|^`{}\\!$&'()*+,;=~[]".chars() {
        let path = format!("http://h{forbidden}st/clip.mp4");
        assert_eq!(classify(&path), None, "{path:?}");
    }
    for path in [
        "rtsp://[zz]/stream",
        "rtsp://a..b/stream",
        "rtsp://h~st/stream",
    ] {
        assert_eq!(classify(path), None, "{path:?}");
    }
}

/// Only the space, the tab, CR and LF are taken off the ends, not the spaces of Unicode.
#[test]
fn ends_observed_by_the_oracle() {
    for path in [
        "http://host/clip.mp4\u{a0}",
        "http://host/clip.mp4\u{3000}",
        "http://host/clip.mp4\u{b}",
        "\u{a0}rtsp://host/stream",
        "C:\\v\\a.mp4\u{a0}",
        "C:\\v\\a.mp4\u{3000}",
        "C:\\v\\a.mp4\u{c}",
    ] {
        assert_eq!(classify(path), None, "{path:?}");
    }
    for path in ["\u{a0}http://host/clip.mp4", "\u{3000}http://host/clip.mp4"] {
        assert_eq!(classify(path), Some(File), "{path:?}");
    }
    // The oracle says `file`: the original looks for `http://` before trimming. It is an
    // address all the same, and treated as one.
    let spaced = " \t\r\nhttp://host/clip.mp4 \t\r\n";
    assert_eq!(classify(spaced), Some(Network));
}

/// U+3002 splits the labels of a server as a dot does.
#[test]
fn ideographic_dots_observed_by_the_oracle() {
    for name in ["a\u{3002}b", "host\u{3002}"] {
        let path = format!("http://{name}/clip.mp4");
        assert_eq!(classify(&path), Some(Network), "{path:?}");
    }
    for name in [
        "a\u{3002}\u{3002}b",
        "a.\u{3002}b",
        "\u{3002}host",
        "host\u{3002}\u{3002}",
        "\u{3002}",
    ] {
        let path = format!("http://{name}/clip.mp4");
        assert_eq!(classify(&path), None, "{path:?}");
    }
}
