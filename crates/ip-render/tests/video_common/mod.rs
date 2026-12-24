//! Small videos made by ffmpeg itself, the same way as the tests of `ip-video`, and the
//! elements that show them.

#![allow(dead_code, clippy::unwrap_used)] // Each test file uses a part of it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ip_model::{DisplayItem, ImageItem};
use ip_video::Ffmpeg;

/// The real programs, or `None` with a message that the test harness does not capture.
pub fn ffmpeg() -> Option<Ffmpeg> {
    let found = Ffmpeg::locate().ok();
    if found.is_none() {
        let message = "SKIPPED: ffmpeg not found, a video test did not run\n";
        // A test cannot fail for want of a message.
        let _ = io::stderr().write_all(message.as_bytes());
    }
    found
}

pub fn scratch(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Runs ffmpeg on a source of its own to make `name`.
fn make(ffmpeg: &Ffmpeg, name: &str, source: &str) -> PathBuf {
    let file = scratch(name).join("clip.mp4");
    let status = Command::new(ffmpeg.program())
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"])
        .args(["-f", "lavfi", "-i", source, "-c:v", "mpeg4", "-q:v", "2"])
        .arg(&file)
        .status()
        .unwrap();
    assert!(status.success(), "ffmpeg could not make {name}");
    file
}

/// A second of red, 64 by 48.
pub fn red(ffmpeg: &Ffmpeg, name: &str) -> PathBuf {
    make(ffmpeg, name, "color=c=red:size=64x48:rate=10:duration=1")
}

/// A second of a moving test picture, 64 by 48.
pub fn moving(ffmpeg: &Ffmpeg, name: &str) -> PathBuf {
    make(ffmpeg, name, "testsrc=size=64x48:rate=10:duration=1")
}

/// An element in the corner that shows the file at `path`.
pub fn clip(path: &Path, size: (i32, i32)) -> ImageItem {
    let mut item = ImageItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.base.name = "clip".to_owned();
    item.image.file_path = Some(path.to_string_lossy().into_owned());
    (item.image.width, item.image.height) = size;
    item
}

pub fn items(path: &Path, size: (i32, i32)) -> [DisplayItem; 1] {
    [DisplayItem::Image(clip(path, size))]
}

/// Red but for what the colors of the video lose.
pub fn is_red([blue, green, red, _]: [u8; 4]) -> bool {
    blue < 20 && green < 20 && red > 230
}

/// Whether `done` becomes true within a few seconds.
pub fn soon(mut done: impl FnMut() -> bool) -> bool {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(5) {
        if done() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

/// Whether some process holds the video at `file`.
#[cfg(target_os = "linux")]
pub fn read_by_a_process(file: &Path) -> bool {
    let wanted = format!("file:{}", file.display());
    let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
    entries
        .filter_map(|entry| entry.file_name().to_string_lossy().parse::<u32>().ok())
        .any(|pid| {
            let line = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            line.split(|&b| b == 0).any(|arg| arg == wanted.as_bytes())
        })
}
