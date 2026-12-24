//! The videos of the image elements, and who owns their decoders.
//!
//! The renderer does: one [`VideoPlayer`] per path in use, however many elements and
//! profiles show it, so one `ffmpeg` and one thread that keeps the latest frame. It is
//! opened on a thread of its own, because the file is read first, and it plays in a loop
//! from then on, without sound and at its own pace, whatever the pace of the frames
//! drawn. A player nobody has asked for during [`LIFE`] is dropped, which ends its thread
//! and its process: like a picture, and as long as the C# keeps one. Another thread does
//! the dropping (`reaper`), which would hold the frames.
//!
//! Memory is bounded: at most [`MOST`] videos play at once, and the frames of one are
//! never larger than `open::MOST_PIXELS`.
//!
//! Unlike the original, a video that cannot be played leaves the placeholder, under the
//! layer of the element.

mod arrival;
pub(crate) mod bar;
mod clip;
mod open;
mod playing;
mod reaper;
mod volume;
#[cfg(test)]
mod wiring_tests;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use ip_model::Guid;
use skia_safe::Image;

use self::arrival::report;
use self::bar::Bar;
use self::clip::{Clip, State};
use self::reaper::Reaper;
use super::store::ImageLoadError;

/// A video not asked for this long is stopped.
const LIFE: Duration = Duration::from_secs(10);
/// Videos that play at once.
const MOST: usize = 8;
/// Why a stream or a video of the network shows nothing.
pub(crate) const NOT_PLAYED: &str = "network videos and streams are not played yet";
const TOO_MANY: &str = "too many videos at once";

/// What one frame shows of a video.
pub(crate) struct Shot {
    /// The size of the video, which an element without one of its own takes.
    pub(crate) size: (i32, i32),
    /// `None` until the first frame.
    pub(crate) picture: Option<Image>,
    pub(crate) bar: Bar,
}

/// The videos in use, by path.
#[derive(Default)]
pub(crate) struct Videos {
    clips: HashMap<String, Clip>,
    /// Where `ffmpeg` is looked for; `None` for beside the program and in `PATH`.
    pub(crate) folders: Option<Vec<PathBuf>>,
    errors: Vec<ImageLoadError>,
    closing: Reaper<State>,
}

impl Videos {
    /// What to show of the video at `path`, asked at `now` by an element of this
    /// volume: `None` while it is being opened, or when it has failed. The error is why
    /// it is not even tried now.
    pub(crate) fn shot(
        &mut self,
        path: &str,
        volume: i32,
        now: Duration,
    ) -> Result<Option<Shot>, &'static str> {
        if !self.clips.contains_key(path) {
            let playing = |clip: &&Clip| !matches!(clip.state, State::Failed);
            if self.clips.values().filter(playing).count() >= MOST {
                return Err(TOO_MANY);
            }
            let state = State::Opening(open::start(path, self.folders.clone()));
            self.clips.insert(path.to_owned(), Clip::new(state, now));
        }
        let Some(clip) = self.clips.get_mut(path) else {
            return Ok(None);
        };
        clip.used = now;
        clip.heard.add(volume);
        let State::Playing(playing) = &mut clip.state else {
            return Ok(None);
        };
        match playing.shot(clip.heard.shown()) {
            (shot, None) => Ok(Some(shot)),
            (shot, Some(trouble)) => {
                report(&mut self.errors, path, trouble.reason);
                if !trouble.given_up {
                    return Ok(Some(shot));
                }
                let over = std::mem::replace(&mut clip.state, State::Failed);
                self.closing.take(over);
                Ok(None)
            }
        }
    }

    /// The size of the video at `path`, `(0, 0)` while it is not open.
    pub(crate) fn size(&self, path: &str) -> (i32, i32) {
        match self.clips.get(path).map(|clip| &clip.state) {
            Some(State::Playing(playing)) => playing.size(),
            _ => (0, 0),
        }
    }

    /// Whether the video at `path` has been found not to play.
    pub(crate) fn failed(&self, path: &str) -> bool {
        let state = self.clips.get(path).map(|clip| &clip.state);
        matches!(state, Some(State::Failed))
    }

    /// The frame drawn at `now` is over; `profile` is `None` when its elements do not
    /// count for the volume, as in a preview.
    pub(crate) fn end_frame(&mut self, profile: Option<Guid>, now: Duration) {
        for clip in self.clips.values_mut() {
            match profile {
                Some(profile) => clip.heard.end_frame(profile, now),
                None => clip.heard.discard(),
            }
        }
    }

    /// Stops the videos not asked for during [`LIFE`].
    pub(crate) fn sweep(&mut self, now: Duration) {
        let old = |clip: &Clip| now.saturating_sub(clip.used) >= LIFE;
        let gone = self.clips.extract_if(|_, clip| old(clip));
        for (_, clip) in gone {
            self.closing.take(clip.state);
        }
    }

    /// Stops the video at `path`, so that the next request opens it again.
    pub(crate) fn forget(&mut self, path: &str) {
        if let Some(clip) = self.clips.remove(path) {
            self.closing.take(clip.state);
        }
    }

    #[cfg(test)]
    fn volume_of(&self, path: &str) -> i32 {
        self.clips.get(path).map_or(-1, |clip| clip.heard.shown())
    }

    pub(crate) fn take_errors(&mut self) -> Vec<ImageLoadError> {
        std::mem::take(&mut self.errors)
    }
}

/// The videos still in use are let go too; `closing` then waits for them.
impl Drop for Videos {
    fn drop(&mut self) {
        for (_, clip) in self.clips.drain() {
            self.closing.take(clip.state);
        }
    }
}
