//! Lists of videos: an `.m3u` plays its first entry, as the original does
//! (`M3UPlaylist.Parse` of FlyleafLib, observed by `tools/oracle/video-player`); an
//! `.m3u8` is read by FFmpeg.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{TestResult, ffmpeg, frames, make, moving, scratch};
use ip_video::{Ffmpeg, PlayerOptions, Size, VideoPlayer};

fn list(video: &std::path::Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    let list = video.with_file_name(name);
    fs::write(&list, text)?;
    Ok(list)
}

fn plays(ffmpeg: &Ffmpeg, list: &std::path::Path) -> TestResult {
    let player = VideoPlayer::open(ffmpeg, list, PlayerOptions::default())?;
    assert_eq!(player.info().size, Size::new(64, 48), "{}", list.display());
    frames(&player, 0, 3)?;
    assert_eq!(ffmpeg.probe(list)?.size, Size::new(64, 48));
    Ok(())
}

fn refused(ffmpeg: &Ffmpeg, list: &std::path::Path) -> String {
    let answer = VideoPlayer::open(ffmpeg, list, PlayerOptions::default());
    answer.err().map(|e| e.to_string()).unwrap_or_default()
}

#[test]
fn an_m3u_plays_its_first_entry() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let video = moving(&ffmpeg, "lists-m3u", 10, 3)?;
    let whole = format!(
        "#EXTM3U\n#EXTINF:3,x\n#EXTVLCOPT:a=b\n{}\n#EXTINF:3,y\ngone.mp4\n",
        video.display()
    );
    plays(&ffmpeg, &list(&video, "whole.m3u", &whole)?)?;
    // A name alone is taken from the folder of the list; a BOM and CRLF do not matter.
    let beside = "\u{feff}#EXTINF:3,x\r\nmoving.mp4\r\n";
    plays(&ffmpeg, &list(&video, "beside.M3U", beside)?)?;
    Ok(())
}

#[test]
fn what_a_list_cannot_play_is_said_in_words() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let video = moving(&ffmpeg, "lists-refused", 10, 1)?;
    let empty = list(&video, "empty.m3u", "#EXTM3U\nmoving.mp4\n")?;
    let message = refused(&ffmpeg, &empty);
    assert!(message.contains("has no video"), "{message}");
    let far = "#EXTM3U\n#EXTINF:-1,x\nhttp://127.0.0.1:9/live.ts\n";
    let message = refused(&ffmpeg, &list(&video, "far.m3u", far)?);
    assert!(message.contains("network"), "{message}");
    // Refused before any connection is tried: only `file` is allowed to FFmpeg.
    let segments = "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1.0,\n\
                    http://127.0.0.1:9/seg0.ts\n#EXT-X-ENDLIST\n";
    let segments = list(&video, "segments.m3u8", segments)?;
    for programs in [&ffmpeg, &Ffmpeg::new(ffmpeg.program().to_owned(), None)] {
        let message = refused(programs, &segments);
        assert!(message.contains("network"), "{message}");
    }
    Ok(())
}

#[test]
fn an_m3u8_of_local_segments_plays() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    // MPEG-2 segments: FFmpeg reads no size from MPEG-4 ones.
    let playlist = scratch("lists-m3u8")?.join("local.m3u8");
    let picture = "testsrc=size=64x48:rate=10:duration=3";
    let as_segments = ["-f", "lavfi", "-i", picture, "-c:v", "mpeg2video"];
    let whole_list = ["-hls_time", "1", "-hls_playlist_type", "vod", "-f", "hls"];
    make(
        &ffmpeg,
        &playlist,
        &[as_segments.as_slice(), &whole_list].concat(),
    )?;
    plays(&ffmpeg, &playlist)
}
