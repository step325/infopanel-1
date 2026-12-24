//! How long one play of a video is, as counted by the passes that ended well. It matters
//! when the header does not give the length of the video stream, as in MKV and WebM.

use crate::VideoInfo;

/// What the passes have counted so far.
#[derive(Debug, Default)]
pub(crate) struct Measure {
    /// What the last complete pass that played the video once counted.
    last: Option<u64>,
    /// The count that is believed.
    length: Option<u64>,
}

/// Whether a count is as long as the file says it is, to one frame. A shorter one may be
/// the truth, with a longer sound, or a read that stopped without saying so.
fn reaches_the_file(info: &VideoInfo, frames: u64) -> bool {
    let file = info.duration.map(|d| info.frame_rate.frames_in(d));
    file.is_none_or(|all| frames + 1 >= all)
}

impl Measure {
    /// Frames of one play, if a count is believed.
    pub(crate) fn length(&self) -> Option<u64> {
        self.length
    }

    /// Takes in a pass that `ffmpeg` ended well and that sent `frames` while playing the
    /// video `repetitions` times. A count is believed at once if the pass was `clean`, with
    /// no error written, and it is as long as the file; otherwise when the pass before gave
    /// the same: a damaged file writes the same error at every pass and can still be
    /// counted.
    pub(crate) fn count(&mut self, info: &VideoInfo, frames: u64, repetitions: u32, clean: bool) {
        if repetitions == 1 {
            let seen_before = self.last.replace(frames) == Some(frames);
            let believed = seen_before || (clean && reaches_the_file(info, frames));
            self.length = believed.then_some(frames);
            return;
        }
        // A seam between two plays may add a frame.
        let times = u64::from(repetitions);
        let off = |play: u64| frames.abs_diff(play * times) > times;
        if self.length.is_some_and(off) {
            self.forget();
        }
    }

    /// Counts again from nothing.
    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
