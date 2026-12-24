//! Opening a video away from the drawing thread.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use ip_video::{Ffmpeg, PlayerOptions, Size, VideoError, VideoPlayer, search_dirs};

/// The largest frame asked of `ffmpeg`, that of a 1080p screen: a larger video is scaled
/// down, which keeps a player near 40 MB. The original decodes on the graphics card at
/// the size of the file.
const MOST_PIXELS: u64 = 1920 * 1080;

/// The size of the frames of a video larger than [`MOST_PIXELS`], in its proportions;
/// `None` for its own.
fn within(size: Size) -> Option<Size> {
    let pixels = u64::from(size.width) * u64::from(size.height);
    if pixels <= MOST_PIXELS {
        return None;
    }
    let scale = (MOST_PIXELS as f64 / pixels as f64).sqrt();
    let side = |side: u32| ((f64::from(side) * scale) as u32).max(1);
    Some(Size::new(side(size.width), side(size.height)))
}

fn open(file: &Path, folders: Option<Vec<PathBuf>>) -> Result<VideoPlayer, VideoError> {
    let folders = folders.unwrap_or_else(|| {
        let program = env::current_exe().ok();
        search_dirs(program.as_deref(), env::var_os("PATH").as_deref())
    });
    let ffmpeg = Ffmpeg::find_in(folders)?;
    let size = within(ffmpeg.probe(file)?.size);
    let options = PlayerOptions {
        size,
        ..PlayerOptions::default()
    };
    VideoPlayer::open(&ffmpeg, file, options)
}

/// Opens the video at `path` on a thread of its own. A player that arrives after the
/// receiver is gone is dropped there.
pub(super) fn start(
    path: &str,
    folders: Option<Vec<PathBuf>>,
) -> Receiver<Result<VideoPlayer, String>> {
    let (sender, receiver) = channel();
    let file = PathBuf::from(path);
    let told = sender.clone();
    let spawned = thread::Builder::new()
        .name("video-open".into())
        .spawn(move || {
            let player = open(&file, folders).map_err(|error| error.to_string());
            drop(told.send(player));
        });
    if let Err(error) = spawned {
        drop(sender.send(Err(VideoError::Thread(error).to_string())));
    }
    receiver
}

#[cfg(test)]
mod tests {
    use ip_video::Size;

    use super::within;

    #[test]
    fn only_a_video_larger_than_a_full_screen_is_scaled_down() {
        assert_eq!(within(Size::new(1920, 1080)), None);
        assert_eq!(within(Size::new(1080, 1920)), None);
        assert_eq!(within(Size::new(3840, 2160)), Some(Size::new(1920, 1080)));
        assert_eq!(within(Size::new(8000, 1000)), Some(Size::new(4072, 509)));
    }
}
