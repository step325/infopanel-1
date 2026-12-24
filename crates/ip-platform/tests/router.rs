//! What the hidden window of the system thread makes of what Windows tells it. The
//! numbers are those of the Windows headers; the rules are deduced from `App.xaml.cs`
//! (`:400-440`), `MainWindow.xaml.cs` (`:185-205`) and `GlobalHotkeyService.cs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::time::Duration;

use ip_platform::{
    Effect, HotkeyAction, MenuCommand, RESUME_DELAY, Router, Signal, StopwatchAction, SystemEvent,
};

const SUSPEND: usize = 4;
const RESUME_CRITICAL: usize = 6;
const RESUME_SUSPEND: usize = 7;
const RESUME_AUTOMATIC: usize = 18;
const BATTERY_STATUS: usize = 10;

fn power(router: &mut Router, what: usize) -> Vec<Effect> {
    router.route(Signal::Power(what))
}

#[test]
fn suspending_is_told_and_a_waiting_resume_is_dropped() {
    let mut router = Router::default();
    assert_eq!(
        power(&mut router, SUSPEND),
        [Effect::CancelResume, Effect::Tell(SystemEvent::Suspending)]
    );
}

#[test]
fn a_resume_is_told_a_second_later_and_once() {
    let mut router = Router::default();
    power(&mut router, SUSPEND);
    assert_eq!(power(&mut router, RESUME_AUTOMATIC), [Effect::ResumeLater]);
    // The second message of the same resume, when the user is there.
    assert_eq!(power(&mut router, RESUME_SUSPEND), []);
    assert_eq!(
        router.route(Signal::ResumeDue),
        [Effect::Tell(SystemEvent::Resumed)]
    );
    assert_eq!(RESUME_DELAY, Duration::from_millis(1000));
}

#[test]
fn either_message_of_a_resume_is_enough() {
    for first in [RESUME_SUSPEND, RESUME_AUTOMATIC, RESUME_CRITICAL] {
        let mut router = Router::default();
        power(&mut router, SUSPEND);
        assert_eq!(power(&mut router, first), [Effect::ResumeLater], "{first}");
    }
    // A critical suspension is not announced.
    let mut router = Router::default();
    assert_eq!(power(&mut router, RESUME_AUTOMATIC), [Effect::ResumeLater]);
    assert_eq!(power(&mut router, BATTERY_STATUS), []);
}

/// The original stops the panels when the end is asked for; here when it is certain, so
/// a shutdown another program cancels leaves them running.
#[test]
fn the_end_of_the_session_is_told_only_when_certain() {
    let mut router = Router::default();
    assert_eq!(router.route(Signal::SessionEnd(false)), []);
    assert_eq!(
        router.route(Signal::SessionEnd(true)),
        [
            Effect::CancelResume,
            Effect::Tell(SystemEvent::SessionEnding)
        ]
    );
}

#[test]
fn the_icon_opens_the_window_shows_the_menu_and_comes_back() {
    let mut router = Router::default();
    let told = |event| vec![Effect::Tell(event)];
    let open = told(SystemEvent::Menu(MenuCommand::Open));
    assert_eq!(router.route(Signal::Tray(0x202)), open);
    assert_eq!(router.route(Signal::Tray(0x205)), [Effect::ShowMenu]);
    assert_eq!(
        router.route(Signal::Tray(0x405)),
        told(SystemEvent::NotificationClicked)
    );
    assert_eq!(router.route(Signal::Tray(0x200)), []);
    assert_eq!(router.route(Signal::Chosen(MenuCommand::Exit.id())), {
        told(SystemEvent::Menu(MenuCommand::Exit))
    });
    assert_eq!(router.route(Signal::Chosen(0)), []);
    // Explorer was restarted.
    assert_eq!(router.route(Signal::TaskbarCreated), [Effect::AddIcon]);
}

#[test]
fn a_hotkey_tells_the_action_registered_under_its_number() {
    let mut router = Router::default();
    let start = HotkeyAction::Stopwatch(StopwatchAction::Start);
    router.register(3, start.clone());
    assert_eq!(
        router.route(Signal::Hotkey(3)),
        [Effect::Tell(SystemEvent::Hotkey(start))]
    );
    assert_eq!(router.route(Signal::Hotkey(4)), []);
    assert_eq!(router.take_registered(), [3]);
    assert_eq!(router.route(Signal::Hotkey(3)), []);
}
