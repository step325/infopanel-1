//! What a round of drawing is to the capture boxes: whether it takes the presses of the
//! system, and whether one of the boxes listens.

use std::sync::atomic::Ordering;

use crate::AppState;
use crate::pages::Screen;

/// Nothing is on the screen: no box listens.
pub(crate) fn stop_listening(state: &AppState) {
    state.listening.store(false, Ordering::SeqCst);
}

/// Before the boxes are drawn: none listens until one says so.
pub(crate) fn begin_round(screen: &mut Screen<'_>, batch_ends: bool) {
    stop_listening(screen.state);
    screen.view.batch_ends = batch_ends;
}

/// After the boxes are drawn. What was pressed with no box listening is for none: left in
/// the queue, the next box entered could take it.
pub(crate) fn end_round(screen: &mut Screen<'_>) {
    if !screen.view.batch_ends || screen.state.listening.load(Ordering::SeqCst) {
        return;
    }
    if !super::taken::drain(screen.backend).is_empty() {
        screen.view.system_tells = true;
    }
}
