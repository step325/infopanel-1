//! Small videos made by ffmpeg itself, and ways to look at the processes.

#![allow(dead_code)] // Each test file uses a part of it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ip_video::{Ffmpeg, VideoFrame, VideoPlayer};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Longest a test waits for one frame, on a busy machine too.
pub const PATIENCE: Duration = Duration::from_secs(20);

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

pub fn scratch(name: &str) -> io::Result<PathBuf> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Runs ffmpeg to make `file`; `input` is what comes before the output name.
pub fn make(ffmpeg: &Ffmpeg, file: &Path, input: &[&str]) -> TestResult {
    let status = Command::new(ffmpeg.program())
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y"])
        .args(input)
        .arg(file)
        .status()?;
    match status.success() {
        true => Ok(()),
        false => Err(format!("ffmpeg could not make {}", file.display()).into()),
    }
}

/// A moving test picture of 64 by 48.
pub fn moving(
    ffmpeg: &Ffmpeg,
    name: &str,
    rate: u32,
    seconds: u32,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let file = scratch(name)?.join("moving.mp4");
    let source = format!("testsrc=size=64x48:rate={rate}:duration={seconds}");
    make(
        ffmpeg,
        &file,
        &["-f", "lavfi", "-i", &source, "-c:v", "mpeg4"],
    )?;
    Ok(file)
}

/// The next `count` frames, none skipped as long as the reader keeps up.
pub fn frames(player: &VideoPlayer, after: u64, count: usize) -> Result<Vec<VideoFrame>, String> {
    let mut seen = after;
    let mut frames = Vec::with_capacity(count);
    while frames.len() < count {
        let frame = player
            .wait_newer(seen, PATIENCE)
            .ok_or_else(|| format!("no frame after {seen}: {:?}", player.state()))?;
        seen = frame.sequence;
        frames.push(frame);
    }
    Ok(frames)
}

/// Processes whose command line names `file`, this one left out.
#[cfg(target_os = "linux")]
pub fn reading(file: &Path) -> Vec<u32> {
    let wanted = format!("file:{}", file.display());
    let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
    entries
        .filter_map(|entry| entry.file_name().to_string_lossy().parse::<u32>().ok())
        .filter(|pid| {
            let line = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            line.split(|&b| b == 0).any(|arg| arg == wanted.as_bytes())
        })
        .collect()
}

/// Whether no process holds the video any more.
#[cfg(target_os = "linux")]
pub fn let_go(video: &Path) -> bool {
    reading(video).is_empty()
}

/// Windows does not delete a file that a process has open. Deletes it.
#[cfg(not(target_os = "linux"))]
pub fn let_go(video: &Path) -> bool {
    fs::remove_file(video).is_ok()
}
