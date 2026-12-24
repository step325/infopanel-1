//! An ffmpeg that dies, says nothing or stops, played by a shell script.

#![cfg(unix)]

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use common::{TestResult, frames, scratch};
use ip_video::{Ffmpeg, PlayerOptions, PlayerState, VideoError, VideoPlayer};

const MS: Duration = Duration::from_millis(1);

fn open(name: &str) -> Result<(VideoPlayer, PathBuf), Box<dyn std::error::Error>> {
    let video = scratch("failure")?.join(format!("{name}.mp4"));
    fs::write(&video, "")?;
    let runs = PathBuf::from(format!("{}.runs", video.display()));
    fs::write(&runs, "")?;
    let closed = video.with_extension("mp4.closed");
    if closed.exists() {
        fs::remove_file(closed)?;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/fake-ffmpeg.sh");
    let options = PlayerOptions {
        start_timeout: 400 * MS,
        stall_timeout: 400 * MS,
        retry_delay: 50 * MS,
        ..PlayerOptions::default()
    };
    let player = VideoPlayer::open(&Ffmpeg::new(script, None), &video, options)?;
    Ok((player, runs))
}

fn runs(file: &Path) -> usize {
    fs::read_to_string(file).map_or(0, |text| text.lines().count())
}

fn gives_up(player: &VideoPlayer) -> Result<String, String> {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let PlayerState::Failed(reason) = player.state() {
            return Ok(reason);
        }
        thread::sleep(20 * MS);
    }
    Err(format!("still {:?}", player.state()))
}

#[test]
fn after_three_runs_without_a_frame_it_gives_up_and_says_why() -> TestResult {
    for (name, said) in [
        ("fails", "decoder exploded"),
        ("empty", "no frame"),
        ("silent", "no frame for"),
    ] {
        let (player, log) = open(name)?;
        let reason = gives_up(&player)?;
        assert!(reason.contains(said), "{name}: {reason}");
        assert_eq!(runs(&log), 3, "{name}");
        assert!(player.latest().is_none());
        // Nothing starts it again: whoever asks is told.
        let answer = player.resize(None);
        assert!(matches!(answer, Err(VideoError::GivenUp(_))), "{answer:?}");
    }
    Ok(())
}

#[test]
fn a_video_that_was_playing_is_tried_again_until_it_is_back() -> TestResult {
    let (player, log) = open("gap")?;
    let first = frames(&player, 0, 1)?;
    let deadline = Instant::now() + Duration::from_secs(20);
    let reason = loop {
        if let PlayerState::Retrying(reason) = player.state() {
            break reason;
        }
        assert!(Instant::now() < deadline, "{:?}", player.state());
        thread::sleep(20 * MS);
    };
    assert!(reason.contains("share gone"), "{reason}");
    player.resize(None)?;
    frames(&player, first[0].sequence, 1)?;
    assert!(runs(&log) >= 6);
    assert_ne!(player.state(), PlayerState::Retrying(reason));
    Ok(())
}

#[test]
fn an_ffmpeg_without_encoders_is_refused_in_words() -> TestResult {
    let video = scratch("failure")?.join("any.mp4");
    fs::write(&video, "")?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/decode-only-ffmpeg.sh");
    let answer = VideoPlayer::open(&Ffmpeg::new(script, None), &video, PlayerOptions::default());
    let message = answer
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default();
    assert!(message.contains("cannot write raw pictures"), "{message}");
    Ok(())
}

#[test]
fn a_process_that_stops_sending_is_killed_and_started_again() -> TestResult {
    let (player, log) = open("stalls")?;
    let got = frames(&player, 0, 4)?;
    assert!(got.iter().all(|f| f.position == Duration::ZERO));
    assert!(runs(&log) >= 4);
    // It did send frames, so it is never given up.
    assert_eq!(player.state(), PlayerState::Playing);
    Ok(())
}

#[test]
fn a_drop_does_not_wait_for_a_process_that_closed_its_output_and_stays() -> TestResult {
    let (player, log) = open("lingers")?;
    frames(&player, 0, 1)?;
    let closed = log.with_extension("closed");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !closed.exists() {
        assert!(Instant::now() < deadline, "the output was not closed");
        thread::sleep(10 * MS);
    }
    // The worker meets a closed output at once; this cannot be seen from outside.
    thread::sleep(300 * MS);
    let started = Instant::now();
    drop(player);
    // Waiting for the process would take what is left of two seconds.
    let took = started.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
    Ok(())
}
