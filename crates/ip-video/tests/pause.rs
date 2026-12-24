//! Pausing, and stopping the player.

mod common;

use std::thread;
use std::time::{Duration, Instant};

use common::{PATIENCE, TestResult, ffmpeg, frames, let_go, moving};
use ip_video::{PlayerOptions, PlayerState, Size, VideoPlayer};

const MS: Duration = Duration::from_millis(1);

#[test]
fn a_pause_holds_the_picture_and_the_video_goes_on_from_there() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "pause-hold", 10, 4)?;
    let player = VideoPlayer::open(&ffmpeg, &file, PlayerOptions::default())?;
    frames(&player, 0, 3)?;
    player.set_paused(true);
    assert!(player.is_paused());
    thread::sleep(300 * MS);
    let held = player.latest().ok_or("no frame")?;
    // Longer than the stall timeout would be noticed as: a pause is not a stall.
    thread::sleep(700 * MS);
    assert_eq!(player.latest().map(|f| f.sequence), Some(held.sequence));
    assert_eq!(player.state(), PlayerState::Paused);
    assert!(player.wait_newer(held.sequence, 100 * MS).is_none());
    player.set_paused(false);
    let next = player
        .wait_newer(held.sequence, PATIENCE)
        .ok_or("no frame")?;
    let frames_on = u32::try_from(next.sequence - held.sequence)?;
    assert_eq!(next.position, held.position + 100 * MS * frames_on);
    assert!(frames_on <= 2, "{frames_on}");
    assert_eq!(player.state(), PlayerState::Playing);
    Ok(())
}

#[test]
fn a_paused_video_still_shows_a_picture_of_a_new_size() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "pause-resize", 10, 4)?;
    let options = PlayerOptions {
        paused: true,
        ..PlayerOptions::default()
    };
    let player = VideoPlayer::open(&ffmpeg, &file, options)?;
    let first = frames(&player, 0, 1)?;
    assert!(player.wait_newer(first[0].sequence, 400 * MS).is_none());
    player.resize(Some(Size::new(32, 24)))?;
    let other = player
        .wait_newer(first[0].sequence, PATIENCE)
        .ok_or("no frame")?;
    assert_eq!(other.picture.width(), 32);
    assert!(player.wait_newer(other.sequence, 400 * MS).is_none());
    Ok(())
}

/// Dropping the player ends every process it started, the one of the next pass too.
#[test]
fn stopping_leaves_no_process() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    // Frames too big for a pipe keep the process of a pass from having ended already.
    let options = || PlayerOptions {
        size: Some(Size::new(320, 240)),
        ..PlayerOptions::default()
    };
    for (paused, name) in [(false, "pause-stop"), (true, "pause-stop-paused")] {
        // Half a second from the end the process of the next pass is there too.
        let file = moving(&ffmpeg, name, 10, 2)?;
        let player = VideoPlayer::open(&ffmpeg, &file, options())?;
        frames(&player, 0, 14)?;
        player.set_paused(paused);
        #[cfg(target_os = "linux")]
        assert_eq!(common::reading(&file).len(), 2, "paused: {paused}");
        let started = Instant::now();
        drop(player);
        assert!(started.elapsed() < 2000 * MS, "{:?}", started.elapsed());
        assert!(let_go(&file), "paused: {paused}");
    }
    Ok(())
}
