//! Playing real files with the real ffmpeg.

mod common;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use common::{PATIENCE, TestResult, ffmpeg, frames, make, moving, scratch};
use ip_frame::PixelFormat;
use ip_video::{Ffmpeg, PlayerOptions, PlayerState, Size, VideoFrame, VideoPlayer};

const MS: Duration = Duration::from_millis(1);

fn sized(width: u32, height: u32) -> PlayerOptions {
    PlayerOptions {
        size: Some(Size::new(width, height)),
        ..PlayerOptions::default()
    }
}

/// Which frame of the video player this is, from zero.
fn number(frame: &VideoFrame) -> u32 {
    u32::try_from(frame.sequence - 1).unwrap_or(u32::MAX)
}

/// The video has `length` frames: each comes back with its picture and its instant.
fn repeats_every(got: &[VideoFrame], length: u32, interval: Duration) {
    let mut seen = HashMap::new();
    for frame in got {
        let index = number(frame) % length;
        assert_eq!(frame.position, interval * index, "frame {}", number(frame));
        let first = seen.entry(index).or_insert_with(|| frame.picture.clone());
        assert_eq!(
            first.data(),
            frame.picture.data(),
            "frame {}",
            number(frame)
        );
    }
    assert!(
        got.iter().any(|f| number(f) >= length),
        "it never started again"
    );
    assert_ne!(seen[&0].data(), seen[&(length / 2)].data());
}

#[test]
fn bgra_frames_of_the_asked_size_with_their_instants() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = scratch("play-red")?.join("a red 'quoted' & (one) à 100%.mp4");
    let red = "color=c=red:size=64x48:rate=10:duration=3";
    make(&ffmpeg, &file, &["-f", "lavfi", "-i", red, "-c:v", "mpeg4"])?;
    let player = VideoPlayer::open(&ffmpeg, &file, sized(32, 24))?;
    assert_eq!(player.info().size, Size::new(64, 48));
    assert_eq!(player.size(), Size::new(32, 24));
    let got = frames(&player, 0, 4)?;
    for frame in &got {
        assert_eq!(frame.position, 100 * MS * number(frame));
    }
    let picture = &got[3].picture;
    assert_eq!((picture.width(), picture.height()), (32, 24));
    assert_eq!(picture.format(), PixelFormat::Bgra8888);
    let pixel = &picture.data()[..4];
    assert!(pixel[0] < 8 && pixel[1] < 8 && pixel[2] > 246, "{pixel:?}");
    assert_eq!(pixel[3], 255);
    assert_eq!(player.state(), PlayerState::Playing);
    // A limit beyond what a clock can add to is still a limit.
    assert!(player.wait_newer(0, Duration::MAX).is_some());
    Ok(())
}

#[test]
fn the_video_starts_again_at_its_end_without_a_gap() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    // Two seconds, so that each pass is a process of its own.
    let file = moving(&ffmpeg, "play-loop", 20, 2)?;
    let player = VideoPlayer::open(&ffmpeg, &file, PlayerOptions::default())?;
    let started = Instant::now();
    let mut arrivals = Vec::new();
    let mut got: Vec<VideoFrame> = Vec::new();
    while got.len() < 90 {
        let seen = got.last().map_or(0, |f| f.sequence);
        got.push(player.wait_newer(seen, PATIENCE).ok_or("no frame")?);
        arrivals.push(started.elapsed());
    }
    repeats_every(&got, 40, 50 * MS);
    // 89 intervals of 50 ms, and no wait for the next process at the seams.
    let whole = arrivals[89] - arrivals[0];
    assert!(whole > 4000 * MS && whole < 6500 * MS, "{whole:?}");
    let seam = got.iter().position(|f| number(f) == 40).ok_or("no seam")?;
    let wait = arrivals[seam] - arrivals[seam - 1];
    assert!(wait < 500 * MS, "{wait:?}");
    Ok(())
}

#[test]
fn a_video_shorter_than_two_seconds_wraps_inside_one_process() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "play-short", 10, 1)?;
    // In MKV the stream has no duration, and the file is as long as its longer sound.
    let mkv = file.with_file_name("long-sound.mkv");
    let picture = "testsrc=size=64x48:rate=10:duration=1";
    let inputs = ["-f", "lavfi", "-i", picture, "-f", "lavfi", "-i"];
    let codecs = ["sine=duration=1.6", "-c:v", "mpeg4", "-c:a", "aac"];
    make(&ffmpeg, &mkv, &[inputs.as_slice(), &codecs].concat())?;
    let alone = Ffmpeg::new(ffmpeg.program().to_owned(), None);
    for (programs, video) in [(&ffmpeg, &file), (&ffmpeg, &mkv), (&alone, &mkv)] {
        let player = VideoPlayer::open(programs, video, PlayerOptions::default())?;
        repeats_every(&frames(&player, 0, 45)?, 10, 100 * MS);
    }
    Ok(())
}

/// The limit written in the crate documentation: with a sound, `ffmpeg` may send the last
/// frame twice where one process starts the video again.
#[test]
fn at_29_97_the_position_is_at_most_one_frame_ahead_at_a_seam() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = scratch("play-ntsc")?.join("short.mp4");
    let picture = "testsrc=size=64x48:rate=30000/1001";
    let inputs = ["-f", "lavfi", "-i", picture, "-f", "lavfi", "-i"];
    // 36 frames, 1.2 s, under a longer sound: played twice by each process.
    let codecs = [
        "sine=duration=1.7",
        "-frames:v",
        "36",
        "-c:v",
        "mpeg4",
        "-c:a",
        "aac",
    ];
    make(&ffmpeg, &file, &[inputs.as_slice(), &codecs].concat())?;
    let player = VideoPlayer::open(&ffmpeg, &file, PlayerOptions::default())?;
    let got = frames(&player, 0, 100)?;
    let pictures: Vec<&[u8]> = got[..36].iter().map(|f| f.picture.data()).collect();
    let rate = player.info().frame_rate;
    for frame in &got {
        let shown = (0..36u32).find(|&i| pictures[i as usize] == frame.picture.data());
        let told = (0..36u32).find(|&i| rate.time_of(i.into()) == frame.position);
        let (shown, told) = shown.zip(told).ok_or("a frame outside the video")?;
        let ahead = (told + 36 - shown) % 36;
        assert!(ahead <= 1, "frame {}: {ahead}", number(frame));
    }
    Ok(())
}

#[test]
fn a_new_size_applies_to_the_frames_that_follow() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "play-resize", 10, 3)?;
    let player = VideoPlayer::open(&ffmpeg, &file, PlayerOptions::default())?;
    let native = frames(&player, 0, 2)?;
    assert_eq!(native[1].picture.data().len(), 64 * 48 * 4);
    player.resize(Some(Size::new(17, 11)))?;
    assert_eq!(player.size(), Size::new(17, 11));
    let deadline = Instant::now() + PATIENCE;
    let mut seen = native[1].sequence;
    loop {
        let frame = player.wait_newer(seen, PATIENCE).ok_or("no frame")?;
        seen = frame.sequence;
        if frame.picture.width() == 17 {
            assert_eq!(frame.picture.height(), 11);
            assert_eq!(frame.position, Duration::ZERO);
            break;
        }
        assert!(Instant::now() < deadline);
    }
    assert!(player.resize(Some(Size::new(0, 0))).is_err());
    assert_eq!(player.size(), Size::new(17, 11));
    Ok(())
}
