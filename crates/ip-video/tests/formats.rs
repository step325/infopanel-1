//! Only containers that name no other file are opened. FFmpeg tells a list by what is in
//! it, whatever its name: a list in a file called `.mp4` would open what it names, and on
//! Windows that can be a path of a server.

mod common;

use std::fs;

use common::{TestResult, ffmpeg, frames, make, moving, scratch};
use ip_video::{Ffmpeg, PlayerOptions, VideoError, VideoPlayer};

const DASH: &str = r#"<?xml version="1.0"?>
<MPD xmlns="urn:mpeg:dash:schema:mpd:2011" type="static" mediaPresentationDuration="PT1S"
     minBufferTime="PT1S" profiles="urn:mpeg:dash:profile:isoff-on-demand:2011">
  <Period><AdaptationSet mimeType="video/mp4" contentType="video">
    <Representation id="v" bandwidth="100000" width="64" height="48">
      <BaseURL>moving.mp4</BaseURL>
    </Representation>
  </AdaptationSet></Period>
</MPD>
"#;

#[test]
fn a_list_under_the_name_of_a_video_is_not_opened() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let video = moving(&ffmpeg, "formats-lists", 10, 1)?;
    let segment = video.with_file_name("seg.ts");
    let picture = "testsrc=size=64x48:rate=10:duration=1";
    make(
        &ffmpeg,
        &segment,
        &["-f", "lavfi", "-i", picture, "-c:v", "mpeg2video"],
    )?;
    // FFmpeg 9.1 refuses an HLS list called `.mp4` by itself: the row does not tell
    // whether the formats are given. `args_tests.rs` does, with a list called `.m3u8`.
    let hls = "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1.0,\nseg.ts\n#EXT-X-ENDLIST\n";
    let concat = "ffconcat version 1.0\nfile 'moving.mp4'\n";
    let alone = Ffmpeg::new(ffmpeg.program().to_owned(), None);
    for (name, text) in [("hls.mp4", hls), ("concat.mp4", concat), ("dash.mp4", DASH)] {
        let file = video.with_file_name(name);
        fs::write(&file, text)?;
        for programs in [&ffmpeg, &alone] {
            let answer = programs.probe(&file);
            assert!(
                matches!(answer, Err(VideoError::Unreadable { .. })),
                "{name}: {answer:?}"
            );
            let opened = VideoPlayer::open(programs, &file, PlayerOptions::default());
            assert!(opened.is_err(), "{name}");
        }
    }
    Ok(())
}

#[test]
fn the_containers_of_videos_play() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let folder = scratch("formats-containers")?;
    let picture = "testsrc=size=64x48:rate=10:duration=1";
    for (name, codec) in [
        ("a.mp4", "mpeg4"),
        ("a.mov", "mpeg4"),
        ("a.mkv", "mpeg4"),
        ("a.webm", "libvpx-vp9"),
        ("a.avi", "mpeg4"),
    ] {
        let file = folder.join(name);
        make(
            &ffmpeg,
            &file,
            &["-f", "lavfi", "-i", picture, "-c:v", codec],
        )?;
        let player = VideoPlayer::open(&ffmpeg, &file, PlayerOptions::default())?;
        frames(&player, 0, 3)?;
    }
    Ok(())
}
