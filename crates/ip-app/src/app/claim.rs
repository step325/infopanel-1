//! The claim of the data folder: one program at a time, and what a second start is told.

use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use ip_platform::{ANSWER_WAIT, Claim, Instance, claim};

use super::Wiring;
use crate::AppError;
use crate::session::Event;
use crate::system::ThisProgram;
use crate::takeover::claim_or_end_other;

/// For the program to show its windows and say so: less than the other start waits.
const SHOW_LIMIT: Duration = ANSWER_WAIT.saturating_sub(Duration::from_secs(1));

/// Asks the main thread for the windows and says whether it showed them in time. It does
/// not when it is stuck, still starting, or ending.
fn show(events: Sender<Event>) -> impl FnMut() -> bool + Send + 'static {
    move || {
        let (shown, answer) = channel();
        // The request, and `shown` with it, is dropped once nobody listens any more.
        events.send(Event::Show(shown)).is_ok() && answer.recv_timeout(SHOW_LIMIT).is_ok()
    }
}

/// The claim on the data folder. The process of the program offers to end one that does
/// not answer; the tests are only told.
pub(super) fn claim_data(wiring: &Wiring, events: Sender<Event>) -> Result<Instance, AppError> {
    let claim = || claim(&wiring.folders.data);
    let found = if wiring.owns_process {
        claim_or_end_other(&ThisProgram, claim)?
    } else {
        Some(claim()?)
    };
    match found {
        Some(Claim::First(mut instance)) => {
            instance.on_show(show(events))?;
            Ok(instance)
        }
        Some(Claim::Running { answer, process }) => {
            Err(AppError::AlreadyRunning { answer, process })
        }
        None => Err(AppError::LeftRunning),
    }
}
