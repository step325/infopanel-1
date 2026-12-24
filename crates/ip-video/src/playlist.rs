//! Lists of videos. An `.m3u` is read here, as `M3UPlaylist.Parse` of the player of the
//! original does; an `.m3u8` is left to FFmpeg.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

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

/// The video to play for `file`: the file itself, or the first entry of an `.m3u`. A
/// relative entry is taken from the folder of the list.
pub(crate) fn target(file: &Path) -> Result<PathBuf, VideoError> {
    let extension = file.extension();
    if !extension.is_some_and(|e| e.eq_ignore_ascii_case("m3u")) {
        return Ok(file.to_owned());
    }
    if !file.is_file() {
        return Err(VideoError::FileNotFound(file.to_owned()));
    }
    let text = read(file)?;
    let entry = first_entry(&text).ok_or_else(|| VideoError::NoVideo(file.to_owned()))?;
    if is_network(entry) {
        return Err(VideoError::NetworkList(file.to_owned()));
    }
    let folder = file.parent().unwrap_or_else(|| Path::new(""));
    Ok(folder.join(entry))
}

#[cfg(test)]
#[path = "playlist_tests.rs"]
mod tests;
