//! Finding `ffmpeg` and `ffprobe`. FFmpeg is not built into the program.

use std::env;
use std::env::consts::EXE_SUFFIX;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::VideoError;

/// The programs to run.
#[derive(Debug, Clone)]
pub struct Ffmpeg {
    program: PathBuf,
    ffprobe: Option<PathBuf>,
}

/// Folders to look in, in order: the one of the program, then `PATH`. Relative entries of
/// `PATH` are left out: they would mean whatever folder the program happens to be in.
/// The `FFmpeg` folder of the original is not searched: its build cannot write frames.
pub fn search_dirs(program: Option<&Path>, path: Option<&OsStr>) -> Vec<PathBuf> {
    let beside = program.and_then(Path::parent).map(Path::to_owned);
    let listed = path.into_iter().flat_map(env::split_paths);
    beside
        .into_iter()
        .chain(listed.filter(|dir| dir.is_absolute()))
        .collect()
}

#[cfg(unix)]
fn runnable(metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn runnable(_: &fs::Metadata) -> bool {
    true
}

fn first(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    let file = format!("{name}{EXE_SUFFIX}");
    dirs.iter()
        .map(|dir| dir.join(&file))
        .find(|path| fs::metadata(path).is_ok_and(|m| m.is_file() && runnable(&m)))
}

impl Ffmpeg {
    /// The given programs, without looking for them. Without `ffprobe` the videos are
    /// read from what `ffmpeg` writes about them.
    pub fn new(program: PathBuf, ffprobe: Option<PathBuf>) -> Self {
        Self { program, ffprobe }
    }

    /// The programs beside this one or in `PATH`.
    pub fn locate() -> Result<Self, VideoError> {
        let program = env::current_exe().ok();
        let path = env::var_os("PATH");
        Self::find_in(search_dirs(program.as_deref(), path.as_deref()))
    }

    /// The programs in the first of the folders that has each of them.
    pub fn find_in(dirs: impl IntoIterator<Item = PathBuf>) -> Result<Self, VideoError> {
        let dirs: Vec<PathBuf> = dirs.into_iter().collect();
        let program = first(&dirs, "ffmpeg").ok_or(VideoError::FfmpegNotFound)?;
        Ok(Self::new(program, first(&dirs, "ffprobe")))
    }

    /// The `ffmpeg` that is run.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// The `ffprobe` that is run, if there is one.
    pub fn ffprobe(&self) -> Option<&Path> {
        self.ffprobe.as_deref()
    }
}
