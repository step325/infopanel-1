use eframe::egui::ViewportCommand as Command;
use ip_model::{InterfaceSettings, Profiles, Settings};
use ip_store::{DataDir, Store};

use super::{Facts, Window, viewport};
use crate::AppState;
use crate::state::WindowRequest;

fn settings(to_tray: bool, close_to_minimize: bool, start_minimized: bool) -> InterfaceSettings {
    InterfaceSettings {
        minimize_to_tray: to_tray,
        close_to_minimize,
        start_minimized,
        ..InterfaceSettings::default()
    }
}

const MINIMIZED: Facts = Facts {
    close_requested: false,
    minimized: true,
    maximized: false,
    size: None,
};

const CLOSING: Facts = Facts {
    close_requested: true,
    minimized: false,
    maximized: false,
    size: None,
};

#[test]
fn minimizing_hides_only_with_a_notification_icon() {
    let settings = settings(true, false, false);
    let mut window = Window::default();
    assert!(window.update(MINIMIZED, &settings, false, None).is_empty());
    let mut window = Window::default();
    let commands = window.update(MINIMIZED, &settings, true, None);
    assert_eq!(commands, [Command::Visible(false)]);
    assert!(window.hidden());
    // Once: the next frame says nothing more.
    assert!(window.update(MINIMIZED, &settings, true, None).is_empty());
}

/// The icon may come after the window was minimized, as at logon with a slow Explorer:
/// the window then hides. If the icon goes away a hidden window comes back.
#[test]
fn a_minimized_window_follows_the_icon_that_comes_and_goes() {
    let settings = settings(true, false, false);
    let mut window = Window::default();
    assert!(window.update(MINIMIZED, &settings, false, None).is_empty());
    let came = window.update(MINIMIZED, &settings, true, None);
    assert_eq!(came, [Command::Visible(false)]);
    assert!(window.hidden() && !window.just_minimized());
    let gone = window.update(MINIMIZED, &settings, false, None);
    assert_eq!(gone, [Command::Visible(true)]);
    assert!(!window.hidden());
    let back = window.update(MINIMIZED, &settings, true, None);
    assert_eq!(back, [Command::Visible(false)]);
}

/// Without "Minimize to tray" an icon that comes changes nothing.
#[test]
fn an_icon_hides_nothing_when_the_setting_is_off() {
    let settings = settings(false, false, false);
    let mut window = Window::default();
    window.update(MINIMIZED, &settings, false, None);
    assert!(window.update(MINIMIZED, &settings, true, None).is_empty());
}

#[test]
fn closing_minimizes_when_asked_to() {
    let mut window = Window::default();
    let commands = window.update(CLOSING, &settings(true, true, false), true, None);
    assert_eq!(commands, [Command::CancelClose, Command::Minimized(true)]);
    let mut window = Window::default();
    let plain = settings(true, false, false);
    assert!(window.update(CLOSING, &plain, true, None).is_empty());
}

/// Without an icon to come back from, a closed window would leave the overlays with no
/// way to them: it is minimized instead, whatever the setting.
#[test]
fn closing_minimizes_while_overlays_are_open_and_there_is_no_icon() {
    let plain = settings(false, false, false);
    let shown = || Window {
        overlays_shown: true,
        ..Window::default()
    };
    let mut window = shown();
    let commands = window.update(CLOSING, &plain, false, None);
    assert_eq!(commands, [Command::CancelClose, Command::Minimized(true)]);
    let mut window = shown();
    assert!(window.update(CLOSING, &plain, true, None).is_empty());
}

#[test]
fn exit_closes_for_good() {
    let settings = settings(true, true, false);
    let mut window = Window::default();
    let exit = Some(WindowRequest::Exit);
    let commands = window.update(Facts::default(), &settings, true, exit);
    assert_eq!(commands, [Command::Close]);
    assert!(window.update(CLOSING, &settings, true, None).is_empty());
}

#[test]
fn it_starts_minimized_once() {
    let settings = settings(true, false, true);
    let mut window = Window::default();
    let commands = window.update(Facts::default(), &settings, true, None);
    assert_eq!(commands, [Command::Minimized(true)]);
    let commands = window.update(Facts::default(), &settings, true, None);
    assert!(commands.is_empty());
}

#[test]
fn open_brings_a_hidden_window_back_and_it_stays() {
    let settings = settings(true, false, false);
    let mut window = Window::default();
    window.update(MINIMIZED, &settings, true, None);
    let show = Some(WindowRequest::Show);
    let commands = window.update(MINIMIZED, &settings, true, show);
    assert_eq!(
        commands,
        [
            Command::Visible(true),
            Command::Minimized(false),
            Command::Focus
        ]
    );
    assert!(!window.hidden());
    assert!(window.update(MINIMIZED, &settings, true, None).is_empty());
}

#[test]
fn only_the_size_of_a_normal_window_is_remembered() {
    let mut settings = InterfaceSettings::default();
    let window = Window::default();
    let size = |width, height, maximized| Facts {
        maximized,
        size: Some([width, height]),
        ..Facts::default()
    };
    assert!(!window.remember(size(1000.0, 500.0, false), &mut settings));
    assert!(!window.remember(size(1000.0, 700.0, true), &mut settings));
    assert!(!window.remember(size(1300.0, 900.0, false), &mut settings));
    assert!(window.remember(size(1000.0, 700.0, false), &mut settings));
    assert_eq!((settings.ui_width, settings.ui_height), (1000.0, 700.0));
}

/// The title bar and the taskbar show the icon of the original.
#[test]
fn the_window_is_opened_with_the_icon_of_the_original() {
    // Nothing is read or written there.
    let store = Store::new(DataDir::new(std::env::temp_dir().join("ip-ui-no-data")));
    let profiles = Profiles {
        profiles: Vec::new(),
        format: Default::default(),
    };
    let state = AppState::new(store, Settings::default(), profiles);
    let icon = viewport(&state).icon.unwrap_or_default();
    assert!(icon.width > 0 && icon.height > 0);
    let pixels = usize::try_from(4 * icon.width * icon.height);
    assert_eq!(Ok(icon.rgba.len()), pixels);
}
