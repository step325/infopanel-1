//! The clock the drivers run on.

use std::time::{Duration, Instant};

use ip_transport::{Clock, StopSignal, WallTime};

/// Real time, with the local date the program shows.
#[derive(Debug)]
pub(super) struct SystemClock {
    origin: Instant,
}

impl Default for SystemClock {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    fn wall_time(&self) -> WallTime {
        let offset = crate::clock::local_now().offset_minutes;
        WallTime {
            unix_millis: u64::try_from(crate::clock::utc_millis()).unwrap_or(0),
            utc_offset_seconds: i32::from(offset) * 60,
        }
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }

    fn wait(&self, duration: Duration, stop: &StopSignal) -> bool {
        !stop.wait_timeout(duration)
    }
}
