//! Whether an `ffmpeg` can write pictures at all. The one the original program ships is
//! built without a single encoder: it reads videos for its player and writes nothing.

use std::time::Duration;

use crate::{Ffmpeg, VideoError, args, process};

const LIMIT: Duration = Duration::from_secs(20);

/// Whether the listing of `ffmpeg -encoders` has the one of raw pictures.
fn has_raw_video(listing: &str) -> bool {
    listing
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some("rawvideo"))
}

impl Ffmpeg {
    /// Refuses a program that could describe the video and then never send a frame.
    pub(crate) fn check_raw_video(&self) -> Result<(), VideoError> {
        let program = self.program();
        let output = process::run(program, &args::encoders(), LIMIT).map_err(|source| {
            let program = program.to_owned();
            VideoError::Run { program, source }
        })?;
        match has_raw_video(&output.stdout) {
            true => Ok(()),
            false => Err(VideoError::CannotWriteFrames(program.to_owned())),
        }
    }
}

#[cfg(test)]
#[path = "capability_tests.rs"]
mod tests;
