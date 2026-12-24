//! Which image paths are videos: the condition of `Models/LockedImage.cs`.

const EXTENSIONS: [&str; 7] = [".mp4", ".mkv", ".webm", ".avi", ".mov", ".m3u", ".m3u8"];

/// Where a video is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoLocation {
    /// A file of this computer or of a share: what this crate plays.
    File,
    /// An `rtsp` or `http` stream. The original plays it; this crate does not yet.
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

/// A web address is judged without its query, and only if it names a path on a server.
fn web_video(rest: &str) -> bool {
    let (head, fragment) = match rest.find('#') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let head = head.split('?').next().unwrap_or_default();
    let Some((server, _)) = head.split_once('/') else {
        return false;
    };
    let brackets_close = !server.starts_with('[') || server.contains(']');
    !server.is_empty() && brackets_close && has_video_extension(&format!("{head}{fragment}"))
}

/// Whether the image at `path` is a video, and where it is.
pub fn classify(path: &str) -> Option<VideoLocation> {
    let path = path.trim();
    if after(path, "rtsp://").is_some() || after(path, "rtsps://").is_some() {
        return Some(VideoLocation::Network);
    }
    if let Some(rest) = after(path, "http://").or_else(|| after(path, "https://")) {
        return web_video(rest).then_some(VideoLocation::Network);
    }
    has_video_extension(path).then_some(VideoLocation::File)
}
