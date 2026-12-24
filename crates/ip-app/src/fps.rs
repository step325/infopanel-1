//! The figures of the `FPS` band: each overlay window counts the pictures it is given,
//! as `FpsCounter` counts its paints, and the drawing thread reads them back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ip_model::Guid;
use ip_overlay::{FrameSource, SourceFrame};
use ip_panels::FpsCounter;
use ip_render::{FpsReading, Subscription};

use crate::scenes::Scenes;

/// How often an unchanged picture is given to a window again without the band
/// (that of `ip_render`).
const HEARTBEAT: Duration = Duration::from_secs(1);

/// The frame rate of the settings, which every consumer follows.
#[derive(Clone, Default)]
pub(crate) struct Rate(Arc<AtomicU32>);

impl Rate {
    /// Takes the value of the settings; below one it counts as one.
    pub(crate) fn set(&self, frames_per_second: i32) {
        let rate = u32::try_from(frames_per_second).unwrap_or(0).max(1);
        self.0.store(rate, Ordering::Relaxed);
    }

    /// Frames per second, at least one.
    pub(crate) fn get(&self) -> u32 {
        self.0.load(Ordering::Relaxed).max(1)
    }
}

#[derive(Default, Clone, Copy)]
struct Meter {
    /// How long the latest drawing of the profile took.
    took: Duration,
    frames_per_second: u32,
    frame_time: Duration,
}

/// The figures of each profile; clones share them.
#[derive(Clone, Default)]
pub(crate) struct Meters(Arc<Mutex<HashMap<Guid, Meter>>>);

impl Meters {
    fn lock(&self) -> MutexGuard<'_, HashMap<Guid, Meter>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The drawing of a profile took `took`.
    pub(crate) fn drawn(&self, profile: Guid, took: Duration) {
        self.lock().entry(profile).or_default().took = took;
    }

    /// What the window of a profile measured; zeros before the first half second.
    pub(crate) fn reading(&self, profile: Guid) -> FpsReading {
        let meter = self.lock().get(&profile).copied().unwrap_or_default();
        FpsReading {
            frames_per_second: meter.frames_per_second,
            frame_time_ms: u64::try_from(meter.frame_time.as_millis()).unwrap_or(u64::MAX),
        }
    }

    fn sent(&self, profile: Guid, counter: &mut FpsCounter, now: Duration) {
        let mut meters = self.lock();
        let meter = meters.entry(profile).or_default();
        counter.record(now, meter.took);
        meter.frames_per_second = counter.frames_per_second();
        meter.frame_time = counter.frame_time();
    }
}

/// The frames of one profile, as its window asks for them.
pub(crate) struct ProfileSource {
    profile: Guid,
    subscription: Subscription,
    scenes: Scenes,
    meters: Meters,
    rate: Rate,
    /// The rate of the subscription and of the counter.
    current: u32,
    /// Made at the first picture.
    counter: Option<FpsCounter>,
}

impl ProfileSource {
    pub(crate) fn new(
        profile: Guid,
        subscription: Subscription,
        scenes: Scenes,
        meters: Meters,
        rate: Rate,
    ) -> Self {
        Self {
            profile,
            subscription,
            scenes,
            meters,
            current: rate.get(),
            rate,
            counter: None,
        }
    }
}

impl FrameSource for ProfileSource {
    fn poll(&mut self, now: Duration) -> Option<SourceFrame> {
        let rate = self.rate.get();
        if rate != self.current {
            self.current = rate;
            self.subscription.set_rate(rate);
            self.counter = None;
        }
        let scene = self.scenes.get(self.profile);
        let shows = scene.is_some_and(|scene| scene.profile.show_fps);
        // With the band a window is given a picture at every slot, as the original
        // paints at every tick: that is what is counted.
        let again = if shows { Duration::ZERO } else { HEARTBEAT };
        self.subscription.set_heartbeat(again);
        let found = self.subscription.poll(now)?;
        let counter = self
            .counter
            .get_or_insert_with(|| FpsCounter::new(rate, now));
        self.meters.sent(self.profile, counter, now);
        Some(SourceFrame {
            number: found.number,
            frame: found.frame,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ip_frame::{Frame, PixelFormat};
    use ip_model::{Guid, Profile};
    use ip_overlay::FrameSource;
    use ip_render::SharedFrames;

    use super::{Meters, ProfileSource, Rate};
    use crate::scenes::{Scene, Scenes};

    /// The frames a window takes in `for_time`, one asked every 10 ms.
    fn taken(source: &mut ProfileSource, for_time: Duration) -> u32 {
        let steps = u32::try_from(for_time.as_millis() / 10).unwrap_or(0);
        let asked = (0..=steps).map(|step| Duration::from_millis(10) * step);
        let given = asked.filter(|&now| source.poll(now).is_some()).count();
        u32::try_from(given).unwrap_or(0)
    }

    /// The counter of the original: paints over half a second, at most the target.
    #[test]
    fn a_window_with_the_band_is_given_every_slot_and_counts_them() {
        for (show_fps, frames) in [(false, 2), (true, 11)] {
            let profile = Profile {
                guid: Guid::from_bytes([1; 16]),
                show_fps,
                ..Profile::default()
            };
            let id = profile.guid;
            let scenes = Scenes::default();
            scenes.publish(Scene {
                profile,
                items: Vec::new().into(),
            });
            let shared = SharedFrames::new();
            let meters = Meters::default();
            let rate = Rate::default();
            rate.set(10);
            let subscription = shared.subscribe_window(id, rate.get());
            let mut source =
                ProfileSource::new(id, subscription, scenes, meters.clone(), rate.clone());
            let Ok(frame) = Frame::black(4, 4, PixelFormat::Bgra8888) else {
                unreachable!("a small frame");
            };
            shared.publish(id, frame);
            meters.drawn(id, Duration::from_millis(7));
            assert_eq!(taken(&mut source, Duration::from_secs(1)), frames);
            let reading = meters.reading(id);
            let expected = if show_fps { 10 } else { 2 };
            assert_eq!(reading.frames_per_second, expected, "{show_fps}");
            assert_eq!(reading.frame_time_ms, 7);
        }
    }
}
