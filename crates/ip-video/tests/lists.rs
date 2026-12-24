//! Lists of videos: an `.m3u` plays its first entry, as the original does
//! (`M3UPlaylist.Parse` of FlyleafLib, observed by `tools/oracle/video-player`); an
//! `.m3u8` is read by FFmpeg.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{TestResult, ffmpeg, frames, make, moving, scratch};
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
    let hls = |lines: &str| format!("#EXTM3U\n#EXT-X-TARGETDURATION:1\n{lines}\n");
    fs::write(folder.join("variant.m3u8"), hls(r"\\server\share\a.ts"))?;
    let lists = [
        ("a.m3u", m3u(r"\\server\share\a.mp4")),
        ("b.m3u", m3u("//server/share/a.mp4")),
        ("c.m3u", m3u(r"\\.\pipe\x")),
        ("d.m3u", m3u("file://server/share/a.mp4")),
        ("e.m3u", m3u("variant.m3u8")),
        // What FFmpeg would read by itself, whatever the name of the file.
        ("f.m3u8", hls("#EXTINF:1,\n\\\\server\\share\\a.ts")),
        ("g.m3u8", hls("#EXTINF:1,\nseg.ts\r//server/share/a.ts")),
        (
            "h.m3u8",
            hls("#EXT-X-KEY:METHOD=AES-128,URI=\"\\\\server\\k\""),
        ),
        ("i.m3u8", hls(r"#EXT-X-MAP:URI=\\server\init.mp4")),
        ("j.m3u8", hls(r"crypto:\\server\share\a.ts")),
        ("k.m3u8", hls("http://127.0.0.1:9/a.ts")),
        ("l.m3u8", hls("variant.m3u8")),
        ("m.m3u8", hls("file:variant.m3u8")),
        ("n.mp4", hls(r"\\server\share\a.ts")),
    ];
    for (name, text) in lists {
        let list = folder.join(name);
        fs::write(&list, text)?;
        let answer = no_programs().probe(&list);
        assert!(
            matches!(answer, Err(VideoError::NetworkList(_))),
            "{name}: {answer:?}"
        );
    }
    // Local entries, one of them the list itself, get as far as running a program.
    let local = hls("#EXT-X-KEY:METHOD=AES-128,URI=\"data:,x\"\nlocal.m3u8\nfile:seg.ts\nseg.ts");
    fs::write(folder.join("local.m3u8"), local)?;
    let answer = no_programs().probe(&folder.join("local.m3u8"));
    assert!(matches!(answer, Err(VideoError::Run { .. })), "{answer:?}");
    Ok(())
}
