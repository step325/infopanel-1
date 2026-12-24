//! Where ffmpeg is looked for, and what is said when it is not there.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use ip_video::{Ffmpeg, VideoError, search_dirs};

/// A folder of the build directory with empty executable files in it.
fn folder(name: &str, files: &[&str]) -> std::io::Result<PathBuf> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tools-{name}"));
    fs::create_dir_all(&folder)?;
    for file in files {
        let path = folder.join(format!("{file}{}", std::env::consts::EXE_SUFFIX));
        fs::write(&path, "")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(folder)
}

#[test]
fn beside_the_program_comes_before_the_path() {
    let path = std::env::join_paths(["/one", "relative", "", "/two"]).unwrap_or(OsString::new());
    let root = if cfg!(windows) { r"C:\app" } else { "/app" };
    let program = Path::new(root).join("infopanel");
    let dirs = search_dirs(Some(&program), Some(&path));
    assert_eq!(dirs[0], PathBuf::from(root));
    // Not the `FFmpeg` folder of the original: that build cannot write frames.
    assert!(!dirs.contains(&Path::new(root).join("FFmpeg")));
    // Relative and empty entries would search wherever the program happens to be.
    assert!(
        dirs.iter()
            .all(|d| !d.as_os_str().is_empty() && d != Path::new("relative"))
    );
}

#[test]
fn the_first_folder_that_has_it_wins_and_ffprobe_is_optional() -> std::io::Result<()> {
    let empty = folder("empty", &[])?;
    let alone = folder("alone", &["ffmpeg"])?;
    let both = folder("both", &["ffmpeg", "ffprobe"])?;
    let found = Ffmpeg::find_in([empty.clone(), alone.clone(), both.clone()]);
    let found = found.map(|f| (f.program().to_owned(), f.ffprobe().map(Path::to_owned)));
    let exe = std::env::consts::EXE_SUFFIX;
    let expected = (
        alone.join(format!("ffmpeg{exe}")),
        Some(both.join(format!("ffprobe{exe}"))),
    );
    assert_eq!(found.ok(), Some(expected));
    let without = Ffmpeg::find_in([alone]);
    assert!(without.is_ok_and(|f| f.ffprobe().is_none()));
    Ok(())
}

#[test]
fn a_missing_ffmpeg_is_said_in_words() -> std::io::Result<()> {
    let missing = Ffmpeg::find_in([folder("none", &["ffprobe"])?]);
    let message = match missing {
        Err(error @ VideoError::FfmpegNotFound) => error.to_string(),
        other => format!("{other:?}"),
    };
    assert!(message.contains("FFmpeg was not found"), "{message}");
    assert!(message.contains("next to InfoPanel"), "{message}");
    Ok(())
}
