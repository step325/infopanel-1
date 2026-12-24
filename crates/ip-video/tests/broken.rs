//! A play that stops half way is not the length of the video, however ffmpeg leaves.

#![cfg(unix)]

mod common;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use common::{TestResult, ffmpeg, frames, make, scratch};
use ip_video::{Ffmpeg, PlayerOptions, VideoPlayer};

const FRAME: Duration = Duration::from_millis(40);

/// 75 frames in MKV, which gives no duration of the video: only the passes can count it.
fn after_a_broken_pass(how: &str) -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let video = scratch("broken")?.join(format!("{how}.mkv"));
    let source = "testsrc=size=64x48:rate=25:duration=3";
    make(
        &ffmpeg,
        &video,
        &["-f", "lavfi", "-i", source, "-c:v", "mpeg4"],
    )?;
    let marker = format!("{}.broke", video.display());
    if Path::new(&marker).exists() {
        fs::remove_file(&marker)?;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/breaking-ffmpeg.sh");
    let player = VideoPlayer::open(&Ffmpeg::new(script, None), &video, PlayerOptions::default())?;
    let got = frames(&player, 0, 84)?;
    assert!(Path::new(&marker).exists(), "no pass was broken");
    // Counted by the sequence, after the four of the broken pass: a reader that falls
    // behind on a busy machine misses a frame.
    for frame in &got[4..] {
        let n = u32::try_from(frame.sequence - 5)?;
        assert_eq!(frame.position, FRAME * (n % 75), "{how}: frame {n}");
    }
    Ok(())
}

#[test]
fn a_process_that_dies_half_way_does_not_set_the_length() -> TestResult {
    after_a_broken_pass("dies")
}

#[test]
fn a_process_that_ends_with_errors_does_not_set_the_length() -> TestResult {
    after_a_broken_pass("complains")
}

/// Nothing says it failed: a count short of the file is believed only when seen twice.
#[test]
fn a_read_that_stops_in_silence_does_not_set_the_length() -> TestResult {
    after_a_broken_pass("silent")
}

/// Two frames at 10 a second, and the same error at every pass: the count is believed all
/// the same, or the processes would be spaced apart and leave a hole at every loop.
#[test]
fn a_video_that_complains_at_every_pass_keeps_its_pace() -> TestResult {
    let video = scratch("broken")?.join("moans.mp4");
    fs::write(&video, "")?;
    // The script adds a line at every run.
    fs::write(format!("{}.runs", video.display()), "")?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/fake-ffmpeg.sh");
    let player = VideoPlayer::open(&Ffmpeg::new(script, None), &video, PlayerOptions::default())?;
    let first = frames(&player, 0, 8)?;
    let started = Instant::now();
    frames(&player, first[7].sequence, 30)?;
    // Three seconds of video; half a second for each pair of frames would be over seven.
    let took = started.elapsed();
    assert!(took < Duration::from_secs(5), "{took:?}");
    Ok(())
}
