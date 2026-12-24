//! The rules of `M3UPlaylist.Parse` that do not need a video.

use std::path::Path;

use super::{first_entry, is_network, target};

#[test]
fn the_first_entry_is_the_line_after_the_first_extinf() {
    let list = "\u{feff}#EXTM3U\nignored.mp4\n#EXTINF:3,a\n#EXTVLCOPT:x=y\n b.mp4 \nc.mp4\n";
    assert_eq!(first_entry(list), Some("b.mp4"));
    assert_eq!(first_entry("#EXTINF:3,a\r\nd.mp4\r\n"), Some("d.mp4"));
    for none in ["", "a.mp4\n", "#EXTINF:3,a\n", "#EXTINF:3,a\n\nb.mp4\n"] {
        assert_eq!(first_entry(none), None, "{none:?}");
    }
}

#[test]
fn an_address_is_not_a_path() {
    for far in ["http://host/a.ts", "HTTPS://host/a", "rtsp://camera/x"] {
        assert!(is_network(far), "{far}");
    }
    for near in [
        "a.mp4",
        r"C:\v\a.mp4",
        r"\\server\share\a.mp4",
        "file:///v/a",
    ] {
        assert!(!is_network(near), "{near}");
    }
}

#[test]
fn what_is_not_an_m3u_is_left_as_it_is() {
    for file in ["/v/a.mp4", "/v/m3u8", "/v/m3u"] {
        let answer = target(Path::new(file)).ok().map(|found| found.video);
        assert_eq!(answer.as_deref(), Some(Path::new(file)));
    }
}
