//! Which image paths are videos. Every row but the two groups marked otherwise is what
//! `tools/oracle/video` printed for the condition of `Models/LockedImage.cs` on .NET 8.

use ip_video::VideoLocation::{File, Network};
use ip_video::classify;

#[test]
fn local_paths_observed_by_the_oracle() {
    for path in [
        r"C:\Videos\clip.mp4",
        r"C:\Videos\clip.MKV",
        r"C:\Videos\clip.webm",
        r"C:\Videos\clip.avi",
        r"C:\Videos\clip.Mov",
        r"C:\Videos\list.m3u",
        r"C:\Videos\list.m3u8",
        r"C:\Videos\clip.mp4 ",
        r"C:\Videos\a#b.mp4",
        r"C:\Videos\a?b.mp4",
        r"C:\Videos\a b %41.mp4",
        r"\\server\share\clip.mp4",
        "ftp://host/clip.mp4",
    ] {
        assert_eq!(classify(path), Some(File), "{path:?}");
    }
    for path in [
        r"C:\Videos\clip.wmv",
        r"C:\Videos\clip.gif",
        r"C:\Videos\clip.mp4.png",
        r"C:\Videos\mp4",
        r"C:\Videos\a.mp4#t",
        r"C:\Videos\a.mp4?x=1",
        "clip.mp4.txt",
        "",
    ] {
        assert_eq!(classify(path), None, "{path:?}");
    }
}

#[test]
fn network_paths_observed_by_the_oracle() {
    for path in [
        "rtsp://camera/stream",
        "RTSPS://camera/stream",
        "rtsp://camera/stream?token=1",
        "http://host/clip.mp4",
        "http://host/clip.mp4?sig=a.png",
        "https://host/live.m3u8",
    ] {
        assert_eq!(classify(path), Some(Network), "{path:?}");
    }
    for path in [
        "rtmp://camera/stream.flv",
        "https://host/photo.png?name=a.mp4",
        "https://host/clip.mp4#part",
        "http://host/",
        "http://host.mp4",
        "http://[bad/clip.mp4",
    ] {
        assert_eq!(classify(path), None, "{path:?}");
    }
}

/// Where this port differs: the oracle refused these on Linux, because .NET asks for a
/// drive or a scheme, and the original only runs on Windows.
#[test]
fn paths_without_a_drive_are_files_too() {
    for path in ["/home/user/clip.mp4", "/home/user/a?b.mp4", "clip.mp4"] {
        assert_eq!(classify(path), Some(File), "{path:?}");
    }
}
