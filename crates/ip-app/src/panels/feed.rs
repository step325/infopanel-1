//! The single place between the thread that draws for a panel and the one that
//! speaks to it: the choices of now one way, the last picture made the other.

#[cfg(test)]
mod tests;

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ip_frame::Frame;
use ip_model::Guid;
use ip_panels::{FramePlan, PanelFeed, PanelSettings, SharedPreparer};

use super::wanted::Live;

/// For the first picture of a profile; the panel would be sent black meanwhile.
const FIRST_PICTURE: Duration = Duration::from_millis(500);

/// What the drawing side reads before each picture.
#[derive(Clone)]
pub(super) struct Order {
    pub(super) live: Live,
    /// Known once the panel is open.
    pub(super) plan: Option<FramePlan>,
    pub(super) preparer: Option<SharedPreparer>,
    /// Which opening of the panel: each one is owed its pictures anew.
    pub(super) opening: u64,
}

struct State {
    order: Order,
    /// The last picture made, or why none could be, and of which profile.
    made: Option<(Guid, Result<Arc<Frame>, String>)>,
    /// The profile whose first picture has been waited for.
    waited: Option<Guid>,
}

pub(super) struct Desk {
    state: Mutex<State>,
    drawn: Condvar,
}

fn fits(frame: &Frame, plan: &FramePlan) -> bool {
    (frame.width(), frame.height()) == (plan.width, plan.height)
        && (frame.format(), frame.alpha()) == (plan.format, plan.alpha)
}

impl Desk {
    pub(super) fn new(live: Live) -> Self {
        let order = Order {
            live,
            plan: None,
            preparer: None,
            opening: 0,
        };
        Self {
            state: Mutex::new(State {
                order,
                made: None,
                waited: None,
            }),
            drawn: Condvar::new(),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn set_live(&self, live: Live) {
        self.state().order.live = live;
    }

    pub(super) fn order(&self) -> Order {
        self.state().order.clone()
    }

    pub(super) fn put(&self, profile: Guid, picture: Result<Arc<Frame>, String>) {
        self.state().made = Some((profile, picture));
        self.drawn.notify_all();
    }

    fn take(&self, plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        let mut state = self.state();
        state.order.plan = Some(*plan);
        let Some(profile) = state.order.live.profile else {
            // The next profile does not start from the last picture of this one.
            (state.made, state.waited) = (None, None);
            return Ok(None);
        };
        let none_yet = |state: &mut State| state.made.as_ref().is_none_or(|(of, _)| *of != profile);
        if state.waited != Some(profile) {
            state.waited = Some(profile);
            let waited = self
                .drawn
                .wait_timeout_while(state, FIRST_PICTURE, none_yet);
            state = waited.unwrap_or_else(PoisonError::into_inner).0;
        }
        match &state.made {
            // Said once: the panel starts again.
            Some((of, Err(_))) if *of == profile => {
                let failed = state.made.take().and_then(|(_, picture)| picture.err());
                failed.map_or(Ok(None), Err)
            }
            // Of this profile, or of the one before while the first of this one is
            // drawn: the C# sends nothing new meanwhile.
            Some((_, Ok(frame))) => Ok(fits(frame, plan).then(|| frame.clone())),
            _ => Ok(None),
        }
    }
}

/// The side of the thread that speaks to the panel.
pub(super) struct Feed(pub(super) Arc<Desk>);

impl PanelFeed for Feed {
    fn opened(&mut self, preparer: Option<SharedPreparer>) {
        let mut state = self.0.state();
        state.order.preparer = preparer;
        state.order.opening += 1;
        // A panel opened again may take other pictures.
        state.order.plan = None;
        state.made = None;
        state.waited = None;
    }

    fn settings(&mut self) -> PanelSettings {
        self.0.state().order.live.settings
    }

    fn frame(&mut self, plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        self.0.take(plan)
    }
}
