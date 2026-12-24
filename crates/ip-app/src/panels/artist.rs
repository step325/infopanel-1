//! The thread that makes the pictures of one panel from the frames of its
//! profile (the render task of the C#).

#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ip_frame::{Frame, PixelFormat, Quantize};
use ip_model::Guid;
use ip_panels::FramePlan;
use ip_render::{SharedFrames, Subscription, fit_to_panel};

use super::feed::{Desk, Order};

/// The longest sleep, so that the end of the panel is seen.
const IDLE: Duration = Duration::from_millis(50);

/// The picture of `frame` as the panel takes it (`EnsureBitmapSize`).
fn made(frame: &Frame, plan: &FramePlan) -> Result<Frame, String> {
    let (width, height) = (plan.width, plan.height);
    let fitted = fit_to_panel(frame, width, height, plan.rotation, plan.alpha)
        .map_err(|error| error.to_string())?;
    let converted = match plan.format {
        PixelFormat::Bgra8888 => return Ok(fitted),
        // As Skia draws on the RGB565 surface of a BeadaPanel.
        format @ PixelFormat::Rgb565Le => fitted.convert_quantized(format, Quantize::Nearest),
        format => fitted.convert(format),
    };
    converted.map_err(|error| error.to_string())
}

/// What is followed, and what has been made of it.
#[derive(Default)]
struct Artist {
    subscription: Option<(Guid, u32, Subscription)>,
    /// Opening of the panel, number of the frame and plan of the last picture.
    last: Option<(u64, u64, FramePlan)>,
    next: Option<Instant>,
}

impl Artist {
    fn follow(&mut self, frames: &SharedFrames, profile: Guid, rate: u32) {
        match &mut self.subscription {
            Some((of, at, subscription)) if *of == profile => {
                if *at != rate {
                    *at = rate;
                    subscription.set_rate(rate);
                }
            }
            _ => {
                let subscription = frames.subscribe(profile, rate);
                self.subscription = Some((profile, rate, subscription));
                (self.last, self.next) = (None, None);
            }
        }
    }

    /// Makes one picture if one is due, else waits a little.
    fn turn(&mut self, desk: &Desk, frames: &SharedFrames) {
        let Order {
            live,
            plan,
            preparer,
            opening,
        } = desk.order();
        let (Some(profile), Some(plan)) = (live.profile, plan) else {
            self.subscription = None;
            self.last = None;
            thread::sleep(IDLE);
            return;
        };
        let rate = live.settings.target_fps.clamp(1, 60);
        self.follow(frames, profile, rate);
        let Some((_, _, subscription)) = &self.subscription else {
            return;
        };
        let now = Instant::now();
        if let Some(wait) = self.next.and_then(|next| next.checked_duration_since(now)) {
            thread::sleep(wait.min(IDLE));
            return;
        }
        let after = self.last.map_or(0, |(_, number, _)| number);
        let Some(found) = subscription.latest() else {
            subscription.wait_newer(after, IDLE);
            return;
        };
        // A still profile gives no new number: the opening tells that the picture is
        // to be made again.
        if self.last == Some((opening, found.number, plan)) {
            subscription.wait_newer(after, IDLE);
            return;
        }
        let picture = made(&found.frame, &plan).map(Arc::new);
        if let (Ok(picture), Some(preparer)) = (&picture, preparer) {
            preparer.prepare(picture);
        }
        self.next = Some(now + Duration::from_secs(1) / rate);
        self.last = Some((opening, found.number, plan));
        desk.put(profile, picture);
    }
}

/// Draws for the panel of `desk` until `done`.
pub(super) fn draw(desk: &Desk, frames: &SharedFrames, done: &AtomicBool) {
    let mut artist = Artist::default();
    while !done.load(Ordering::Relaxed) {
        artist.turn(desk, frames);
    }
}
