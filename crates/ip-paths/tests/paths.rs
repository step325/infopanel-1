//! The paths are written as Windows reads them, and judged alike on every system.

use ip_paths::{is_plain_name, is_remote_or_device};

#[test]
fn network_and_device_paths_are_told_apart_from_local_ones() {
    for path in [
        r"\\server\share\a.mp4",
        "//server/share/a.mp4",
        r"\/server\a.mp4",
        r"/\server\a.mp4",
        r"\\server",
        r"\\?\C:\a.mp4",
        r"\\.\pipe\x",
        r"\\?\UNC\server\share\a.mp4",
        r"\??\C:\a.mp4",
        r"\??\UNC\server\share",
        "file://server/share/a.mp4",
        "FILE://Server/share/a.mp4",
        r"file:\\server\share\a.mp4",
        // No host, and a UNC path after it.
        "file:////server/share/a.mp4",
        r"file:///\\server\share\a.mp4",
        "file://localhost//server/share/a.mp4",
        // `\??\` inside an address, however many separators come before it.
        "file:///??/UNC/server/share/a.mp4",
        "file:/??/UNC/server/share/a.mp4",
        r"file:\??\UNC\server\a.mp4",
        "file://localhost/??/UNC/server/a.mp4",
    ] {
        assert!(is_remote_or_device(path), "{path:?}");
    }
    for path in [
        r"C:\v\a.mp4",
        "C:/v/a.mp4",
        "a.mp4",
        r"sub\a.mp4",
        r"..\a.mp4",
        r"\v\a.mp4",
        "/home/user/a.mp4",
        r"C:\v\\a.mp4",
        "file:///C:/a.mp4",
        "file://localhost/C:/a.mp4",
        "file://LocalHost/C:/a.mp4",
        "file:/C:/a.mp4",
        "file:a.mp4",
        "file:",
        "http://host/a.mp4",
        "profile://server/a.mp4",
        "",
        r"\",
        "é",
        "fileé",
    ] {
        assert!(!is_remote_or_device(path), "{path:?}");
    }
}

#[test]
fn a_plain_name_cannot_lead_elsewhere() {
    for name in [
        "a.mp4",
        "a b.png",
        ".hidden",
        "é.png",
        "CONSOLE.txt",
        "COM0",
        "CONIN.png",
        "COM⁴.png",
    ] {
        assert!(is_plain_name(name), "{name:?}");
    }
    for name in [
        "",
        ".",
        "..",
        "a..b",
        r"..\a.mp4",
        r"sub\a.mp4",
        "sub/a.mp4",
        "/a",
        r"\\server\a",
        "C:a.mp4",
        "a.mp4:stream",
        "a.",
        "a ",
        "a\nb",
        "a\0",
        "CON",
        "nul.txt",
        "Com1.png",
        "LPT9",
        "AUX .x",
        "CONIN$",
        "conout$.png",
        "COM¹.png",
        "LPT³",
    ] {
        assert!(!is_plain_name(name), "{name:?}");
    }
}

/// Windows opens the device, a serial port or the console, whatever the folder.
#[test]
fn a_path_that_ends_in_the_name_of_a_device_is_one() {
    for path in [
        r"C:\v\COM3.mp4",
        "nul",
        "sub/con.mkv",
        "CON",
        "aux.webm",
        r"C:\PRN",
        "com1",
        "Com9.avi",
        "LPT1",
        r"v\lpt9.mov",
        "con ",
        "NUL .txt",
        "C:con",
        "COM1:",
        r"sub\nul\",
        "file:///C:/v/con.mp4",
        "conin$",
        r"C:\v\CONOUT$",
        "CONIN$.mp4",
        "COM¹",
        "com².mp4",
        r"v\COM³",
        "LPT¹.mkv",
        "lpt²",
        "LPT³.avi",
        // Whatever stands before the colon, as a drive does.
        "1:con.mp4",
        "é:con",
    ] {
        assert!(is_remote_or_device(path), "{path:?}");
    }
    for path in [
        "console.mp4",
        "com10.mp4",
        "nullo.mp4",
        "COM0.mp4",
        "LPT.mp4",
        r"C:\con\a.mp4",
        "a.con",
        "a.mp4:nul",
        " con",
        "CONIN.mp4",
        "CONOUT.mp4",
        // Windows takes only the superscripts 1, 2 and 3 for a port.
        "COM⁴.mp4",
        "LPT⁰",
    ] {
        assert!(!is_remote_or_device(path), "{path:?}");
    }
}
