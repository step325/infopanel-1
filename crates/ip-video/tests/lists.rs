//! Lists of videos: an `.m3u` plays its first entry, as the original does
//! (`M3UPlaylist.Parse` of FlyleafLib, observed by `tools/oracle/video-player`). An
//! `.m3u8` is not played, on purpose: the original gives it to FFmpeg, but HLS lists are
//! for streams of the network, which are not played yet, and they name other files.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{TestResult, ffmpeg, frames, moving, scratch};
use ip_video::{Ffmpeg, PlayerOptions, Size, VideoError, VideoPlayer};

fn list(video: &Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    let list = video.with_file_name(name);
    fs::write(&list, text)?;
    Ok(list)
}

fn plays(ffmpeg: &Ffmpeg, list: &Path) -> TestResult {
    let player = VideoPlayer::open(ffmpeg, list, PlayerOptions::default())?;
    assert_eq!(player.info().size, Size::new(64, 48), "{}", list.display());
    frames(&player, 0, 3)?;
    assert_eq!(ffmpeg.probe(list)?.size, Size::new(64, 48));
    Ok(())
}

fn refused(ffmpeg: &Ffmpeg, list: &Path) -> String {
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
    Ok(())
}

/// Programs that are not there: whatever gets as far as running one says `Run`.
fn no_programs() -> Ffmpeg {
    Ffmpeg::new("no-such-ffmpeg".into(), None)
}

#[test]
fn a_path_of_a_server_or_a_device_is_not_opened() {
    for path in [
        r"\\server\share\a.mp4",
        "//server/share/a.mp4",
        r"\\.\pipe\a.mp4",
        "file://server/share/a.m3u",
    ] {
        let path = Path::new(path);
        let options = PlayerOptions::default();
        let answer = VideoPlayer::open(&no_programs(), path, options).err();
        assert!(
            matches!(answer, Some(VideoError::NetworkPath(_))),
            "{answer:?}"
        );
        let message = answer.map(|e| e.to_string()).unwrap_or_default();
        assert!(message.contains("drive letter"), "{message}");
        let answer = no_programs().probe(path);
        assert!(
            matches!(answer, Err(VideoError::NetworkPath(_))),
            "{answer:?}"
        );
    }
}

/// Each list is refused from its text alone: nothing is run and nothing it names is read.
#[test]
fn a_list_that_leads_to_a_server_or_a_device_is_not_opened() -> TestResult {
    let folder = scratch("lists-far")?;
    let m3u = |entry: &str| format!("#EXTM3U\n#EXTINF:1,x\n{entry}\n");
    for (name, entry) in [
        ("a.m3u", r"\\server\share\a.mp4"),
        ("b.m3u", "//server/share/a.mp4"),
        ("c.m3u", r"\\.\pipe\x"),
        ("d.m3u", "file://server/share/a.mp4"),
        ("e.m3u", "http://host/live.m3u8"),
        ("f.m3u", "sub/COM3.mp4"),
    ] {
        let list = folder.join(name);
        fs::write(&list, m3u(entry))?;
        let answer = no_programs().probe(&list);
        assert!(
            matches!(answer, Err(VideoError::NetworkList(_))),
            "{name}: {answer:?}"
        );
    }
    Ok(())
}

/// No HLS list and no chain of lists: refused before anything is run.
#[test]
fn an_hls_list_or_a_list_of_lists_is_not_played() -> TestResult {
    let folder = scratch("lists-hls")?;
    let hls = "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1.0,\nseg.ts\n#EXT-X-ENDLIST\n";
    fs::write(folder.join("local.m3u8"), hls)?;
    fs::write(
        folder.join("other.m3u"),
        "#EXTM3U\n#EXTINF:1,x\nmoving.mp4\n",
    )?;
    fs::write(folder.join("to-hls.m3u"), "#EXTINF:1,x\nlocal.M3U8\n")?;
    fs::write(folder.join("to-list.m3u"), "#EXTINF:1,x\nother.m3u\n")?;
    for name in ["local.m3u8", "to-hls.m3u", "to-list.m3u"] {
        let list = folder.join(name);
        let options = PlayerOptions::default();
        let opened = VideoPlayer::open(&no_programs(), &list, options).err();
        let probed = no_programs().probe(&list).err();
        for answer in [opened, probed] {
            assert!(
                matches!(answer, Some(VideoError::HlsList(_))),
                "{name}: {answer:?}"
            );
            let message = answer.map(|e| e.to_string()).unwrap_or_default();
            assert!(message.contains("video file itself"), "{message}");
        }
    }
    Ok(())
}
