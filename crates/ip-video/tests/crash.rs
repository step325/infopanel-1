//! The program is killed while it plays: no ffmpeg is left behind.
//!
//! The test runs itself a second time as the program to kill.

mod common;

use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use common::{TestResult, ffmpeg, frames, let_go, moving};
use ip_video::{Ffmpeg, PlayerOptions, VideoPlayer};

const VIDEO: &str = "IP_VIDEO_TEST_VICTIM";
const PAUSED: &str = "IP_VIDEO_TEST_PAUSED";
const READY: &str = "VICTIM-READY";

/// What the second run does: plays until it is killed.
fn be_the_victim(ffmpeg: &Ffmpeg, video: &Path) -> TestResult {
    let player = VideoPlayer::open(ffmpeg, video, PlayerOptions::default())?;
    frames(&player, 0, 3)?;
    player.set_paused(env::var_os(PAUSED).is_some());
    thread::sleep(Duration::from_millis(300));
    io::stdout().write_all(format!("\n{READY}\n").as_bytes())?;
    io::stdout().flush()?;
    thread::sleep(Duration::from_secs(60));
    Err("nobody killed the victim".into())
}

fn kill_and_look(video: &Path, paused: bool) -> TestResult {
    let mut command = Command::new(env::current_exe()?);
    command
        .args([
            "--exact",
            "no_ffmpeg_outlives_a_killed_program",
            "--nocapture",
        ])
        .env(VIDEO, video)
        .stdout(Stdio::piped());
    if paused {
        command.env(PAUSED, "1");
    }
    let mut victim = command.spawn()?;
    let said = victim.stdout.take().ok_or("no pipe")?;
    let ready = BufReader::new(said)
        .lines()
        .any(|l| l.is_ok_and(|l| l.contains(READY)));
    let held = !let_go(video);
    victim.kill()?;
    victim.wait()?;
    assert!(ready, "the victim did not get to play");
    assert!(held, "no ffmpeg held the video before the kill");
    let deadline = Instant::now() + Duration::from_secs(15);
    while !let_go(video) {
        assert!(
            Instant::now() < deadline,
            "ffmpeg is still there, paused: {paused}"
        );
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

#[test]
fn no_ffmpeg_outlives_a_killed_program() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    if let Some(video) = env::var_os(VIDEO) {
        return be_the_victim(&ffmpeg, &PathBuf::from(video));
    }
    for (paused, name) in [(false, "crash-playing"), (true, "crash-paused")] {
        let video = moving(&ffmpeg, name, 10, 30)?;
        kill_and_look(&video, paused)?;
    }
    Ok(())
}
