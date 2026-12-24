//! A test playing the user on the main window while the overlay windows are watched.

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use ip_app::AppError;
use ip_app::app::{Wiring, run_window};
use ip_app::mailbox;
use ip_model::Guid;

use super::{Seen, Window, fake_windows, frame, to_the_end, window};
use crate::common::DEMO;

/// Runs the program with `user` playing on the main window, then asks it to exit.
/// `seen` is what the overlay windows are asked.
pub fn play(wiring: &Wiring, user: impl FnOnce(&mut Window, &Seen)) {
    let (hand, taken): (_, Receiver<Seen>) = channel();
    let windows = fake_windows(move |seen| hand.send(seen).unwrap());
    let interface = |state, program| -> Result<(), AppError> {
        let seen = taken.recv().unwrap();
        let mut window = window(state, program);
        user(&mut window, &seen);
        window.state_mut().state_mut().exit();
        to_the_end(&mut window);
        Ok(())
    };
    run_window(wiring, mailbox(), windows, interface).unwrap();
}

pub fn demo(window: &Window) -> Guid {
    let state = window.state().state();
    let mut known = state.known_profiles();
    known.find(|p| p.guid.to_string() == DEMO).unwrap().guid
}

/// Lets time pass with the window running.
pub fn wait(window: &mut Window, time: Duration) {
    let end = Instant::now() + time;
    while Instant::now() < end {
        frame(window);
    }
}
