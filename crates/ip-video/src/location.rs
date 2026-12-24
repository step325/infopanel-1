//! Which image paths are videos: the condition of `Models/LockedImage.cs`.

use std::net::Ipv6Addr;

use ip_paths::is_remote_or_device;

const EXTENSIONS: [&str; 7] = [".mp4", ".mkv", ".webm", ".avi", ".mov", ".m3u", ".m3u8"];
/// What `.NET` takes off the ends of an address; the spaces of Unicode stay.
const BLANKS: [char; 4] = [' ', '\t', '\r', '\n'];
/// What splits the labels of a server name: the dot, and the ideographic one.
const DOTS: [char; 2] = ['.', '\u{3002}'];

/// Where a video is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoLocation {
    /// A file of this computer or of a mapped drive: what this crate plays. An `.m3u`
    /// that leads to the network is refused when it is opened. So is an `.m3u8`, on
    /// purpose, unlike the original: it is called a video all the same, so that nobody
    /// takes it for a picture, and opening it says why it is not played.
    File,
    /// An `rtsp` or `http` stream, or a path of another computer or of a device (see
    /// [`ip_paths::is_remote_or_device`]). The original plays them; this crate does not:
    /// the streams not yet, the paths on purpose.
    Network,
}

/// Rest of `text` after `prefix`, whatever the case of its letters.
fn after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

fn has_video_extension(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    EXTENSIONS.iter().any(|end| lower.ends_with(end))
}

/// `.NET` reads an address with no port, an empty one or a number up to 65535.
fn port_reads(port: &str) -> bool {
    let digits = port.bytes().all(|b| b.is_ascii_digit());
    port.is_empty() || (digits && port.parse::<u16>().is_ok())
}

/// A name of a server as `.NET` reads it: letters, digits, `-`, `_` and what is not
/// ASCII, in labels split by dots, U+3002 included, none of them empty but one after a
/// final dot.
fn name_reads(host: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || !c.is_ascii() || "-_".contains(c);
    let mut labels = host.strip_suffix(DOTS).unwrap_or(host).split(DOTS);
    labels.all(|label| !label.is_empty() && label.chars().all(plain))
}

/// What is between brackets must be an IPv6 address, with or without a zone.
fn ipv6_reads(address: &str) -> bool {
    let plain = address.split('%').next().unwrap_or_default();
    plain.parse::<Ipv6Addr>().is_ok()
}

/// Whether `.NET` can read the user, host and port of an address.
fn server_reads(address: &str) -> bool {
    let server = address.split(['/', '?', '#']).next().unwrap_or_default();
    let server = server.split_once('@').map_or(server, |(_, host)| host);
    if server.contains('@') {
        return false;
    }
    if let Some(bracketed) = server.strip_prefix('[') {
        let parts = bracketed.split_once(']');
        return parts.is_some_and(|(address, after)| {
            ipv6_reads(address) && after.strip_prefix(':').is_none_or(port_reads)
        });
    }
    let (host, port) = server.split_once(':').unwrap_or((server, ""));
    name_reads(host) && port_reads(port)
}

/// The escapes of the characters that never need one, decoded as `.NET` does.
fn unescaped(text: &str) -> String {
    let mut parts = text.split('%');
    let mut plain = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let byte = part
            .get(..2)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match byte.filter(|&b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)) {
            Some(byte) => {
                plain.push(char::from(byte));
                plain.push_str(&part[2..]);
            }
            None => {
                plain.push('%');
                plain.push_str(part);
            }
        }
    }
    plain
}

/// A web address is judged without its query, and only if it names a path on a server.
fn web_video(rest: &str) -> bool {
    let (head, fragment) = match rest.find('#') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let head = head.split('?').next().unwrap_or_default();
    let path = format!("{head}{fragment}");
    head.contains('/') && server_reads(head) && has_video_extension(&unescaped(&path))
}

/// Whether the image at `path` is a video, and where it is.
pub fn classify(path: &str) -> Option<VideoLocation> {
    let path = path.trim_matches(BLANKS);
    if let Some(rest) = after(path, "rtsp://").or_else(|| after(path, "rtsps://")) {
        return server_reads(rest).then_some(VideoLocation::Network);
    }
    if let Some(rest) = after(path, "http://").or_else(|| after(path, "https://")) {
        return web_video(rest).then_some(VideoLocation::Network);
    }
    let location = match is_remote_or_device(path) {
        true => VideoLocation::Network,
        false => VideoLocation::File,
    };
    has_video_extension(&unescaped(path)).then_some(location)
}
