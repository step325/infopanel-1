//! The program and the thread of the system: the icon with its menu, the window in the
//! notification area, a second start. The nearest tests are those of `ip-ui` on the
//! window and those of `ip-platform` on the thread itself, neither of which has the
//! program behind it.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod fake_shell;
mod windows_fake;

use std::thread;
use std::time::{Duration, Instant};

use common::Scratch;
use eframe::egui::{ViewportCommand, ViewportId};
use fake_shell::{FakeShell, program};
use ip_app::app::run_window;
use ip_app::{AppError, Program, mailbox};
use ip_platform::{MenuCommand, SystemEvent};
use ip_ui::{AppState, Page};
use windows_fake::{LIMIT, Window, alone, fake_windows, frame, play, to_the_end, until, window};

fn minimize(window: &mut Window) {
    let viewports = &mut window.input_mut().viewports;
    viewports.entry(ViewportId::ROOT).or_default().minimized = Some(true);
}

/// Frames until the window is asked `wanted`.
fn until_asked(window: &mut Window, wanted: ViewportCommand) {
    let started = Instant::now();
    loop {
        frame(window);
        let output = &window.output().viewport_output[&ViewportId::ROOT];
        if output.commands.contains(&wanted) {
            return;
        }
        assert!(started.elapsed() < LIMIT, "never asked {wanted:?}");
    }
}

/// UI-23, 12-32: the icon is slow by a little; the window that starts minimized still
/// finds it at its first round and hides there.
#[test]
fn a_program_that_starts_in_the_notification_area_waits_for_its_icon() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::icon_in(Duration::from_millis(300));
    let wiring = program(&scratch, &shell, |ui| {
        ui.start_minimized = true;
        ui.minimize_to_tray = true;
    });
    let interface = |state: AppState, program: Program| -> Result<(), AppError> {
        assert!(state.tray_available, "before the first round of the window");
        let mut window = window(state, program);
        minimize(&mut window);
        until_asked(&mut window, ViewportCommand::Visible(false));
        window.state_mut().state_mut().exit();
        to_the_end(&mut window);
        Ok(())
    };
    run_window(&wiring, mailbox(), fake_windows(|_| {}), interface).unwrap();
    assert!(
        shell.ended.load(std::sync::atomic::Ordering::SeqCst),
        "removed"
    );
}

/// UI-21, UI-28: hidden only while there is an icon to come back from.
#[test]
fn the_window_follows_the_icon_between_the_notification_area_and_the_taskbar() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::default();
    let wiring = program(&scratch, &shell, |ui| ui.minimize_to_tray = true);
    play(&wiring, |window, _| {
        minimize(window);
        frame(window);
        assert!(!window.state().state().tray_available);
        let output = &window.output().viewport_output[&ViewportId::ROOT];
        assert!(!output.commands.contains(&ViewportCommand::Visible(false)));
        shell.icon(window, true);
        assert!(window.state().state().tray_available);
        shell.icon(window, false);
        assert!(!window.state().state().tray_available);
        shell.icon(window, true);
    });
}

/// UI-25, UI-26, UI-27, 12-32: the click and the menu of the icon.
#[test]
fn the_menu_of_the_icon_shows_the_window_on_its_page_and_ends_the_program() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::with_icon();
    let wiring = program(&scratch, &shell, |ui| ui.minimize_to_tray = true);
    let pages = [
        (MenuCommand::Profiles, Page::Profiles),
        (MenuCommand::Design, Page::Design),
        (MenuCommand::Updates, Page::Updates),
        (MenuCommand::Plugins, Page::Plugins),
        (MenuCommand::UsbPanels, Page::UsbPanels),
        (MenuCommand::Settings, Page::Settings),
        (MenuCommand::Logs, Page::Logs),
        (MenuCommand::About, Page::About),
    ];
    play(&wiring, |window, _| {
        for (command, page) in pages {
            shell.tell(window, SystemEvent::Menu(command));
            until(window, "not on the page", |state| state.page() == page);
        }
        minimize(window);
        frame(window);
        shell.tell(window, SystemEvent::Menu(MenuCommand::Open));
        // The click leaves the page as it was.
        assert_eq!(window.state().state().page(), Page::About);
        shell.tell(window, SystemEvent::Menu(MenuCommand::Exit));
        to_the_end(window);
    });
    assert!(
        shell.ended.load(std::sync::atomic::Ordering::SeqCst),
        "removed"
    );
}

/// The request of a second start reaches a window hidden in the notification area.
#[test]
fn a_second_start_shows_the_window_hidden_in_the_notification_area() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::with_icon();
    let wiring = program(&scratch, &shell, |ui| ui.minimize_to_tray = true);
    let other = wiring.clone();
    play(&wiring, |window, _| {
        minimize(window);
        until_asked(window, ViewportCommand::Visible(false));
        let second = thread::spawn(move || {
            let never = fake_windows(|_| {});
            run_window(&other, mailbox(), never, windows_fake::headless).unwrap_err()
        });
        until_asked(window, ViewportCommand::Visible(true));
        while !second.is_finished() {
            frame(window);
        }
        let said = second.join().unwrap().to_string();
        assert!(said.contains("have been shown"), "{said}");
    });
}
