//! When a frame is shown, which instant of the video it is, and when the process of the
//! next pass is started.

use std::time::{Duration, Instant};

use crate::{Rate, VideoInfo};

/// A video shorter than this is played several times by one process, so that processes
/// are not started many times a second.
const SHORTEST_PASS: Duration = Duration::from_secs(2);
const MOST_REPETITIONS: u32 = 1000;
/// How long before the end of a pass the process of the next one is started.
const LEAD: Duration = Duration::from_secs(1);
/// Longest wait between two attempts on a video that was playing.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

/// The beat of the frames.
#[derive(Debug)]
pub(crate) struct Clock {
    interval: Duration,
    due: Instant,
}

impl Clock {
    /// A clock whose first frame is due now.
    pub(crate) fn new(rate: Rate, now: Instant) -> Self {
        Self {
            interval: rate.interval(),
            due: now,
        }
    }

    /// How long to wait before showing the next frame. After a delay of more than two
    /// frames the beat starts again from now, instead of rushing to catch up.
    pub(crate) fn delay(&mut self, now: Instant) -> Duration {
        if now.saturating_duration_since(self.due) > 2 * self.interval {
            self.due = now;
        }
        let wait = self.due.saturating_duration_since(now);
        self.due += self.interval;
        wait
    }

    /// The next frame is due now, as after a pause.
    pub(crate) fn restart(&mut self, now: Instant) {
        self.due = now;
    }
}

/// How many times one process plays the video.
pub(crate) fn repetitions(duration: Option<Duration>) -> u32 {
    let Some(duration) = duration.filter(|d| !d.is_zero()) else {
        return 1;
    };
    let times = SHORTEST_PASS.as_nanos().div_ceil(duration.as_nanos());
    u32::try_from(times).map_or(MOST_REPETITIONS, |t| t.clamp(1, MOST_REPETITIONS))
}

/// Frames of one play of the video: from the length of its stream, or from a whole
/// pass that played it once. The length of the file also counts a longer sound.
pub(crate) fn frames_of_a_play(info: &VideoInfo, measured: Option<u64>) -> Option<u64> {
    let stated = info
        .video_length
        .map(|d| info.frame_rate.frames_in(d).max(1));
    stated.or(measured)
}

/// How many times one process plays a video of so many frames; once if nobody knows.
pub(crate) fn repetitions_of(rate: Rate, play: Option<u64>) -> u32 {
    repetitions(play.map(|frames| rate.time_of(frames)))
}

/// Instant of the video shown by the given frame of a process.
pub(crate) fn position(rate: Rate, frame: u64, play: Option<u64>, repetitions: u32) -> Duration {
    let per_play = play.filter(|_| repetitions > 1);
    rate.time_of(per_play.map_or(frame, |frames| frame % frames.max(1)))
}

/// Frames a process is expected to send: what a whole play sent, or what the header
/// says, and failing both the length of the file.
pub(crate) fn expected_frames(
    info: &VideoInfo,
    measured: Option<u64>,
    repetitions: u32,
) -> Option<u64> {
    let of_file = || Some(info.frame_rate.frames_in(info.duration?));
    let play = measured.or_else(|| frames_of_a_play(info, None));
    Some(play.or_else(of_file)? * u64::from(repetitions))
}

/// Wait before the next attempt, after so many passes in a row without a frame: past
/// `attempts` it doubles every time, up to 30 seconds.
pub(crate) fn backoff(delay: Duration, failures: u32, attempts: u32) -> Duration {
    let doubled = 2u32.saturating_pow(failures.saturating_sub(attempts));
    delay.saturating_mul(doubled).min(LONGEST_WAIT).max(delay)
}

/// Whether the process of the next pass should be running by now.
pub(crate) fn prestart_due(done: u64, expected: Option<u64>, rate: Rate) -> bool {
    expected.is_none_or(|all| all.saturating_sub(done) <= rate.frames_in(LEAD).max(1))
}

#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;
