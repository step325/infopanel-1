//! The claim of the data folder: one program at a time, and what a second start is told.

use std::sync::mpsc::channel;
use std::time::Duration;

use ip_platform::{ANSWER_WAIT, Claim, Instance, claim};
use ip_store::DataDir;

use super::Wiring;
use crate::AppError;
use crate::logging::Log;
use crate::mail::Mail;
use crate::session::Event;
use crate::system::ThisProgram;
use crate::takeover::claim_or_end_other;

const SOURCE: &str = "program";
/// For the program to show its windows and say so: less than the other start waits.
const SHOW_LIMIT: Duration = ANSWER_WAIT.saturating_sub(Duration::from_secs(1));

/// Asks the main thread for the windows and says whether it showed them in time. It does
/// not when it is stuck, still starting, or ending.
fn show(events: Mail) -> impl FnMut() -> bool + Send + 'static {
    move || {
        let (shown, answer) = channel();
        // The request, and `shown` with it, is dropped once nobody listens any more.
        events.send(Event::Show(shown)).is_ok() && answer.recv_timeout(SHOW_LIMIT).is_ok()
    }
}

/// The claim on the data folder. The process of the program offers to end one that does
/// not answer; the tests are only told.
pub(super) fn claim_data(wiring: &Wiring, events: Mail) -> Result<Instance, AppError> {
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

/// The number of this process beside the data folder, taken away when dropped: before
/// the claim is given up, so that it is never that of another run.
pub(super) struct Number {
    pub(super) data: DataDir,
    pub(super) log: Log,
}

impl Drop for Number {
    fn drop(&mut self) {
        if let Err(error) = ip_platform::forget_process(&self.data) {
            let why = format!("process number left behind: {error}");
            self.log.warning(SOURCE, &why);
        }
    }
}
