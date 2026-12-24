//! The profiles bound to a program (10-26..10-28, UI-62): their windows come and go with
//! the program in front. The nearest tests are those of `ip-editor` on the rule and
//! those of `interface.rs` on the windows, neither of which reads a program in front.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod fake_shell;
mod windows_fake;

use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{DEMO, OTHER, Scratch, add_profile, wiring};
use fake_shell::FakeShell;
use ip_model::{Settings, write_settings};
use windows_fake::{LIMIT, Seen, Window, alone, frame, play, wait};

/// Frames until a window is opened and one is closed, if `closes`.
fn changed(window: &mut Window, seen: &Seen, closes: bool) -> (String, Option<String>) {
    let started = Instant::now();
    let (mut opened, mut closed) = (None, None);
    while opened.is_none() || (closes && closed.is_none()) {
        assert!(started.elapsed() < LIMIT, "{opened:?} {closed:?}");
        frame(window);
        opened = opened.or_else(|| seen.newly_opened());
        closed = closed.or_else(|| seen.newly_closed());
    }
    (opened.unwrap_or_default(), closed)
}

#[test]
fn a_profile_bound_to_a_program_is_shown_while_that_is_in_front() {
    let _turn = alone();
    let scratch = Scratch::new();
    let mut wiring = wiring(&scratch);
    let shell = FakeShell::default();
    wiring.shell = Arc::new(shell.clone());
    let bound = "<TriggerProcessNames>game.exe</TriggerProcessNames>";
    add_profile(&scratch.path().join("data"), "Game", bound);
    let settings = Settings {
        program_specific_panels_enabled: true,
        hide_other_profiles_when_program_specific_shown: true,
        ..Settings::default()
    };
    let file = scratch.path().join("data/settings.xml");
    fs::write(file, write_settings(&settings)).unwrap();
    let front = |name: Option<&str>| {
        *shell.front.lock().unwrap() = name.map(str::to_owned);
    };
    play(&wiring, |window, seen| {
        assert_eq!(seen.opened().0, DEMO);
        front(Some("explorer"));
        wait(window, Duration::from_millis(1100));
        assert_eq!(seen.newly_opened(), None, "not its program");
        front(Some("Game"));
        let (opened, closed) = changed(window, seen, true);
        assert_eq!((opened.as_str(), closed.as_deref()), (OTHER, Some(DEMO)));
        front(None);
        let (opened, closed) = changed(window, seen, true);
        assert_eq!((opened.as_str(), closed.as_deref()), (DEMO, Some(OTHER)));
        // With the other profiles left alone, both are shown.
        let state = window.state_mut().state_mut();
        state
            .settings
            .hide_other_profiles_when_program_specific_shown = false;
        front(Some("game"));
        assert_eq!(changed(window, seen, false).0, OTHER);
        wait(window, Duration::from_millis(300));
        assert_eq!(seen.newly_closed(), None);
    });
}
