//! The main window without a screen: `egui_kittest` draws it frame after frame on this
//! thread, as `eframe` would, and a test plays the user on it.

use std::thread;
use std::time::{Duration, Instant};

use egui_kittest::Harness;
use ip_app::{AppError, Program};
use ip_ui::{AppState, UiApp};

use super::LIMIT;

/// The interface over the real program.
pub type Window = Harness<'static, UiApp<Program>>;

pub fn window(state: AppState, program: Program) -> Window {
    Harness::builder()
        .with_size([1300.0, 2400.0])
        .build_ui_state(
            |ui, app: &mut UiApp<Program>| {
                app.logic(ui.ctx());
                app.show(ui);
            },
            UiApp::new(state, program),
        )
}

/// One frame, and the time for the other threads to do something.
pub fn frame(window: &mut Window) {
    window.step();
    thread::sleep(Duration::from_millis(10));
}

/// Frames until `found` says so.
pub fn until(window: &mut Window, what: &str, mut found: impl FnMut(&AppState) -> bool) {
    let started = Instant::now();
    while !found(window.state().state()) {
        assert!(started.elapsed() < LIMIT, "{what}");
        frame(window);
    }
}

/// Frames until the program has ended, asked by whoever plays it.
pub fn to_the_end(window: &mut Window) {
    let started = Instant::now();
    while !window.state().backend().finished() {
        assert!(started.elapsed() < LIMIT * 3, "the program did not end");
        frame(window);
    }
}

/// The main window nobody touches: what `run_window` is given in most tests.
pub fn headless(state: AppState, program: Program) -> Result<(), AppError> {
    to_the_end(&mut window(state, program));
    Ok(())
}
