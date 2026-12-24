//! The thread that plays: one process for each pass of the video, the next one started
//! a little before the end so that the loop has no gap.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::decoder::Decoder;
use crate::frame::Pool;
use crate::measure::Measure;
use crate::pass::Outcome;
use crate::schedule::{self, Clock};
use crate::shared::Shared;
use crate::{PlayerOptions, Size, VideoInfo, args};

/// Least time between two processes, whatever the file makes them do.
const SPACING: Duration = Duration::from_millis(500);

/// A process and how many times it plays the video.
pub(crate) struct Pass {
    pub(crate) decoder: Decoder,
    pub(crate) repetitions: u32,
}

/// What is told in the place of what `ffmpeg` says, which names the file, when the file
/// is the entry of a list (see `playlist`).
const OF_A_LIST: &str = "the first video of the list cannot be played";

/// What is being played.
pub(crate) struct Job {
    pub(crate) program: PathBuf,
    pub(crate) file: PathBuf,
    /// Whether the file is the entry of a list.
    pub(crate) listed: bool,
    pub(crate) info: VideoInfo,
    pub(crate) options: PlayerOptions,
}

pub(crate) struct Worker {
    pub(crate) job: Job,
    pub(crate) shared: Arc<Shared>,
    pub(crate) pool: Arc<Pool>,
    pub(crate) clock: Clock,
    /// Process of the next pass, with the generation it was started for.
    next: Option<(u64, Pass)>,
    started: Option<Instant>,
    /// Frames of one play, counted by the passes.
    measure: Measure,
    /// Passes in a row that gave no frame.
    failures: u32,
    pub(crate) sequence: u64,
}

impl Worker {
    pub(crate) fn new(job: Job, shared: Arc<Shared>) -> Self {
        Self {
            clock: Clock::new(job.info.frame_rate, Instant::now()),
            job,
            shared,
            pool: Arc::default(),
            next: None,
            started: None,
            measure: Measure::default(),
            failures: 0,
            sequence: 0,
        }
    }

    /// Plays until the player is dropped or the video is given up.
    pub(crate) fn run(mut self) {
        while let Some((size, generation)) = self.shared.wanted() {
            self.one_pass(size, generation);
        }
    }

    fn one_pass(&mut self, size: Size, generation: u64) {
        let ready = self.next.take().filter(|(g, _)| *g == generation);
        let pass = match ready {
            Some((_, pass)) => Ok(pass),
            None if !self.shared.sleep(self.spacing_left(), generation) => return,
            None => self.start(size),
        };
        let (outcome, repetitions) = match pass {
            Ok(pass) => {
                let repetitions = pass.repetitions;
                (self.play(pass, size, generation), repetitions)
            }
            Err(error) => (Outcome::failed(format!("cannot run ffmpeg: {error}")), 1),
        };
        self.after(outcome, repetitions, generation);
    }

    fn after(&mut self, outcome: Outcome, repetitions: u32, generation: u64) {
        match outcome {
            Outcome::Interrupted => {
                self.next = None;
                self.failures = 0;
            }
            Outcome::Ended {
                frames,
                success,
                clean,
                ..
            } if frames > 0 => {
                // A process that died may have stopped anywhere.
                if success {
                    self.measure
                        .count(&self.job.info, frames, repetitions, clean);
                }
                self.failures = 0;
            }
            Outcome::Stalled { frames, .. } if frames > 0 => {
                self.next = None;
                self.failures = 0;
                self.shared.sleep(self.job.options.retry_delay, generation);
            }
            Outcome::Ended { reason, .. } | Outcome::Stalled { reason, .. } => {
                self.failed_pass(reason, generation);
            }
        }
    }

    /// A pass with no picture. A video that never played is given up after a few; one
    /// that did is tried again for as long as the player lives, less and less often.
    fn failed_pass(&mut self, reason: String, generation: u64) {
        let PlayerOptions {
            attempts,
            retry_delay,
            ..
        } = self.job.options;
        let reason = match self.job.listed {
            true => OF_A_LIST.to_owned(),
            false => reason,
        };
        self.next = None;
        // What comes back may not be what was counted.
        self.measure.forget();
        self.failures = self.failures.saturating_add(1);
        if self.failures >= attempts {
            if self.sequence == 0 {
                self.shared.change(|s| s.failed = Some(reason));
                return;
            }
            self.shared.change(|s| s.trouble = Some(reason));
        }
        let wait = schedule::backoff(retry_delay, self.failures, attempts);
        self.shared.sleep(wait, generation);
    }

    fn spacing_left(&self) -> Duration {
        let since = self.started.map(|at| at.elapsed());
        since.map_or(Duration::ZERO, |since| SPACING.saturating_sub(since))
    }

    /// Frames of one play, if anything tells.
    pub(crate) fn play_frames(&self) -> Option<u64> {
        schedule::frames_of_a_play(&self.job.info, self.measure.length())
    }

    fn start(&mut self, size: Size) -> std::io::Result<Pass> {
        let info = self.job.info;
        let repetitions = schedule::repetitions_of(info.frame_rate, self.play_frames());
        let args = args::playback(&self.job.file, size, &info, repetitions);
        let length = size.frame_bytes().map_err(std::io::Error::other)?;
        self.started = Some(Instant::now());
        let pool = Arc::clone(&self.pool);
        let decoder = Decoder::start(&self.job.program, &args, length, pool)?;
        Ok(Pass {
            decoder,
            repetitions,
        })
    }

    /// Starts the process of the next pass when this one is about to end.
    pub(crate) fn prepare(&mut self, size: Size, generation: u64, done: u64, repetitions: u32) {
        let measured = self.measure.length();
        let expected = schedule::expected_frames(&self.job.info, measured, repetitions);
        let due = schedule::prestart_due(done, expected, self.job.info.frame_rate);
        if self.next.is_none() && due && self.spacing_left().is_zero() {
            // A failure here is met again, and counted, when the pass begins.
            self.next = self.start(size).ok().map(|pass| (generation, pass));
        }
    }
}
