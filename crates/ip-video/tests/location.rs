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

/// .NET decodes the escapes of letters before it looks at the extension, and refuses
/// an address whose server or port it cannot read.
#[test]
fn escapes_and_servers_observed_by_the_oracle() {
    for path in [
        "http://host/clip%2Emp4",
        "http://host/clip%2emp4",
        "http://host/clip.%6D%70%34",
        "http://host/clip.%4Dp4",
        "http://host/a%20b.mp4",
        "http://host/a%2Fclip.mp4",
        "http://host/clip%2Qmp4.mp4",
        "http://host/clip%C3%A9.mp4",
        "http://host:/clip.mp4",
        "http://host:0/clip.mp4",
        "http://host:65535/clip.mp4",
        "http://host:00080/clip.mp4",
        "http://user:abc@host/clip.mp4",
        "http://[::1]:80/clip.mp4",
        "http://[::1]/clip.mp4",
        "http://[::1]x/clip.mp4",
    ] {
        assert_eq!(classify(path), Some(Network), "{path:?}");
    }
    for path in [
        "http://host/clip.mp4%3Fx",
        "http://host/clip.mp4%23a",
        "http://host/clip.mp4%2F",
        "http://host/clip%252Emp4",
        "http://host/clip.mp4%",
        "http://host/clip.mp4%20",
        "http://ho%73t/clip.mp4",
        "http://ho st/clip.mp4",
        "http://host:65536/clip.mp4",
        "http://host:99999/clip.mp4",
        "http://host:abc/clip.mp4",
        "http://host:-1/clip.mp4",
        "http://host:+80/clip.mp4",
        "http://a@b@host/clip.mp4",
        "http://:80/clip.mp4",
        "http://a:b:80/clip.mp4",
        "rtsp://host:99999/stream",
        "rtsp://host:abc/stream",
        "rtsp://[bad/stream",
        "rtsp://user:p@ss@camera:554/stream",
        "rtsp:///stream",
    ] {
        assert_eq!(classify(path), None, "{path:?}");
    }
}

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

/// The escapes are decoded in the path of a file too.
#[test]
fn escaped_local_paths_observed_by_the_oracle() {
    for path in [
        r"C:\v\a%2Emp4",
        r"C:\v\a%2emp4",
        r"C:\v\a.%6D%70%34",
        r"\\server\share\a%2Emp4",
        "ftp://host/a%2Emp4",
    ] {
        assert_eq!(classify(path), Some(File), "{path:?}");
    }
    for path in [
        r"C:\v\a.mp4%20",
        r"C:\v\a%252Emp4",
        r"C:\v\a.mp4%3Fx",
        r"C:\v\a.mp4%23a",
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
