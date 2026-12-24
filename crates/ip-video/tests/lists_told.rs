//! What is told of the video of a list: the list, and nothing of what it holds. A profile
//! can name a list that the user cannot read and the elevated program can; its first line
//! must not come back in a message. The nearest tests are those of `lists.rs`, which
//! look at what is refused and why, not at what the message repeats.

mod common;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::{TestResult, ffmpeg, frames, moving, scratch};
use ip_video::{Ffmpeg, PlayerOptions, PlayerState, VideoPlayer};

/// What the first line of the list names.
const SECRET: &str = "only-in-the-list";

fn listing(folder: &std::path::Path, name: &str, entry: &str) -> std::io::Result<PathBuf> {
    let list = folder.join(name);
    fs::write(&list, format!("#EXTM3U\n#EXTINF:1,x\n{entry}\n"))?;
    Ok(list)
}

/// The messages of asking about the list and of playing it.
fn told(ffmpeg: &Ffmpeg, list: &std::path::Path) -> Vec<String> {
    let probed = ffmpeg.probe(list).err().map(|e| e.to_string());
    let opened = VideoPlayer::open(ffmpeg, list, PlayerOptions::default());
    let opened = opened.err().map(|e| e.to_string());
    vec![probed.unwrap_or_default(), opened.unwrap_or_default()]
}

fn assert_of_the_list_alone(messages: &[String]) {
    for message in messages {
        assert!(message.contains("shown.m3u"), "{message:?}");
        assert!(!message.contains(SECRET), "{message:?}");
    }
}

#[test]
fn a_video_of_a_list_that_is_not_there_is_not_named() -> TestResult {
    let folder = scratch("told-gone")?;
    let list = listing(&folder, "shown.m3u", &format!("{SECRET}.mp4"))?;
    let none = Ffmpeg::new("no-such-ffmpeg".into(), None);
    assert_of_the_list_alone(&told(&none, &list));
    Ok(())
}

/// What `ffmpeg` says about a file it cannot read holds its name too.
#[test]
fn a_file_of_a_list_that_is_no_video_is_not_named() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let folder = scratch("told-text")?;
    fs::write(folder.join(format!("{SECRET}.mp4")), "not a video")?;
    let list = listing(&folder, "shown.m3u", &format!("{SECRET}.mp4"))?;
    assert_of_the_list_alone(&told(&ffmpeg, &list));
    Ok(())
}

/// The same while it plays: the video goes away and the player says why it has no
/// frames any more.
#[test]
fn a_video_of_a_list_that_goes_away_while_it_plays_is_not_named() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let video = moving(&ffmpeg, "told-away", 10, 1)?;
    let secret = video.with_file_name(format!("{SECRET}.mp4"));
    fs::rename(&video, &secret)?;
    let list = listing(
        &video.with_file_name(""),
        "shown.m3u",
        &format!("{SECRET}.mp4"),
    )?;
    let options = PlayerOptions {
        retry_delay: Duration::from_millis(50),
        attempts: 2,
        ..PlayerOptions::default()
    };
    let player = VideoPlayer::open(&ffmpeg, &list, options)?;
    frames(&player, 0, 2)?;
    fs::remove_file(&secret)?;
    let started = Instant::now();
    let reason = loop {
        if let PlayerState::Retrying(reason) | PlayerState::Failed(reason) = player.state() {
            break reason;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{:?}",
            player.state()
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(!reason.contains(SECRET), "{reason:?}");
    Ok(())
}
