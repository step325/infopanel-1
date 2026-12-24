//! The job of the thread of one panel: it speaks to the panel, and its artist
//! draws beside it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use ip_panels::{PanelDriver, PanelJob, RunContext, run_panel};
use ip_render::SharedFrames;
use ip_transport::{Clock, StopSignal};

use super::artist;
use super::feed::{Desk, Feed};
use super::links::Links;
use super::observer::Observer;

/// Tells the artist to end, also if the panel ends by a panic.
struct Done<'a>(&'a AtomicBool);

impl Drop for Done<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// What a thread of a panel is made of.
pub(super) struct Job {
    pub(super) driver: Box<dyn PanelDriver>,
    pub(super) desk: Arc<Desk>,
    pub(super) frames: SharedFrames,
    pub(super) observer: Observer,
    pub(super) links: Arc<Links>,
}

impl Job {
    /// Runs the panel until `stop`.
    pub(super) fn run(mut self, stop: &StopSignal) {
        let done = AtomicBool::new(false);
        let (desk, frames) = (&*self.desk, &self.frames);
        let clock: &dyn Clock = &self.links.clock;
        thread::scope(|scope| {
            let artist = thread::Builder::new()
                .name("panel artist".to_owned())
                .spawn_scoped(scope, || artist::draw(desk, frames, &done));
            if let Err(error) = artist {
                self.observer.cannot_draw(&error);
                return;
            }
            let _done = Done(&done);
            let mut feed = Feed(self.desk.clone());
            let job = PanelJob {
                driver: self.driver.as_mut(),
                feed: &mut feed,
                observer: &mut self.observer,
            };
            run_panel(job, RunContext::new(clock, stop));
        });
    }
}
