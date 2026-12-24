//! Lists of videos, and what may be opened at all. An `.m3u` is read here, as
//! `M3UPlaylist.Parse` of the player of the original does. An `.m3u8` is refused: FFmpeg
//! is only let open containers (see `args`).

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use ip_paths::is_remote_or_device;

use crate::VideoError;

/// Bytes of a list that are read: the first entry is at its top.
const MOST: u64 = 1024 * 1024;

/// The address after the first `#EXTINF` line, the VLC options between them skipped.
fn first_entry(text: &str) -> Option<&str> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    lines.find(|line| line.starts_with("#EXTINF"))?;
    let entry = lines.find(|line| !line.starts_with("#EXTVLCOPT"))?.trim();
    (!entry.is_empty()).then_some(entry)
}

/// Whether the entry is an address on the network and not a path.
fn is_network(entry: &str) -> bool {
    let scheme = entry.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|scheme| !scheme.eq_ignore_ascii_case("file"))
}

fn read(list: &Path) -> Result<String, VideoError> {
    let mut bytes = Vec::new();
    File::open(list)
        .and_then(|file| file.take(MOST).read_to_end(&mut bytes))
        .map_err(|error| VideoError::Unreadable {
            file: list.to_owned(),
            reason: error.to_string(),
        })?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether the path, as it is written, names another computer or a device.
fn leads_away(path: &Path) -> bool {
    is_remote_or_device(&path.to_string_lossy())
}

/// The first entry of an `.m3u`, a relative one taken from the folder of the list.
fn entry_of(list: &Path) -> Result<PathBuf, VideoError> {
    if !list.is_file() {
        return Err(VideoError::FileNotFound(list.to_owned()));
    }
    let text = read(list)?;
    let entry = first_entry(&text).ok_or_else(|| VideoError::NoVideo(list.to_owned()))?;
    let refused = || VideoError::NetworkList(list.to_owned());
    // Before and after it is joined, and before the disk is asked about it.
    if is_network(entry) || is_remote_or_device(entry) {
        return Err(refused());
    }
    let folder = list.parent().unwrap_or_else(|| Path::new(""));
    let joined = folder.join(entry);
    match leads_away(&joined) {
        true => Err(refused()),
        false => Ok(joined),
    }
}

/// Whether the name of the file says it is a list of this kind.
fn is_named(file: &Path, kind: &str) -> bool {
    let extension = file.extension();
    extension.is_some_and(|e| e.eq_ignore_ascii_case(kind))
}

/// What a path plays.
#[derive(Debug)]
pub(crate) struct Target {
    /// The video itself.
    pub(crate) video: PathBuf,
    /// The list it is the first entry of.
    list: Option<PathBuf>,
}

impl Target {
    /// Whether the video is the entry of a list.
    pub(crate) fn listed(&self) -> bool {
        self.list.is_some()
    }

    /// `error` as it is to be told. Of the video of a list only the list is named, with
    /// nothing of what it holds: a profile can name a list that the user cannot read and
    /// an elevated program can, and its first line would come back in the message.
    pub(crate) fn told(&self, error: VideoError) -> VideoError {
        let names_the_video = matches!(
            error,
            VideoError::FileNotFound(_)
                | VideoError::NoVideo(_)
                | VideoError::Unreadable { .. }
                | VideoError::NetworkPath(_)
                | VideoError::HlsList(_)
        );
        match &self.list {
            Some(list) if names_the_video => VideoError::ListedVideo(list.clone()),
            _ => error,
        }
    }
}

/// The video to play for `file`: the file itself, or the first entry of an `.m3u`. What
/// is on another computer or is a device, or leads there, is refused.
pub(crate) fn target(file: &Path) -> Result<Target, VideoError> {
    if leads_away(file) {
        return Err(VideoError::NetworkPath(file.to_owned()));
    }
    let listed = is_named(file, "m3u");
    let video = match listed {
        true => entry_of(file)?,
        false => file.to_owned(),
    };
    // No HLS list, and no list that an `.m3u` leads to.
    if is_named(&video, "m3u8") || (listed && is_named(&video, "m3u")) {
        return Err(VideoError::HlsList(file.to_owned()));
    }
    let list = listed.then(|| file.to_owned());
    Ok(Target { video, list })
}

#[cfg(test)]
#[path = "playlist_tests.rs"]
mod tests;
