//! Size, rate and duration of a video, from `ffprobe` if there is one, and otherwise
//! from what `ffmpeg` writes about its input.

mod banner;
mod report;

use std::path::Path;
use std::time::Duration;

use self::banner::Banner;
use crate::{Ffmpeg, VideoError, VideoInfo, args, process};

/// Longest a program may take to describe a file, on a slow disk too.
const LIMIT: Duration = Duration::from_secs(20);

impl Ffmpeg {
    /// Reads the video without playing it. Blocks while a program looks at the file.
    pub fn probe(&self, file: &Path) -> Result<VideoInfo, VideoError> {
        if !file.is_file() {
            return Err(VideoError::FileNotFound(file.to_owned()));
        }
        match self.ask_ffprobe(file) {
            Some(answer) => answer,
            None => self.ask_ffmpeg(file),
        }
    }

    /// `None` when there is no `ffprobe` or it could not answer.
    fn ask_ffprobe(&self, file: &Path) -> Option<Result<VideoInfo, VideoError>> {
        let program = self.ffprobe()?;
        let output = process::run(program, &args::report(file), LIMIT).ok()?;
        output.success.then(|| {
            report::parse(&output.stdout).ok_or_else(|| VideoError::NoVideo(file.to_owned()))
        })
    }

    fn ask_ffmpeg(&self, file: &Path) -> Result<VideoInfo, VideoError> {
        let program = self.program();
        let output = process::run(program, &args::banner(file), LIMIT).map_err(|source| {
            let program = program.to_owned();
            VideoError::Run { program, source }
        })?;
        match banner::parse(&output.stderr) {
            Banner::Video(info) => Ok(info),
            Banner::NoVideo => Err(VideoError::NoVideo(file.to_owned())),
            Banner::Unreadable => {
                let said = output.stderr.lines().rev().find(|l| !l.trim().is_empty());
                let reason = said.unwrap_or("ffmpeg said nothing").trim().to_owned();
                let file = file.to_owned();
                Err(VideoError::Unreadable { file, reason })
            }
        }
    }
}
