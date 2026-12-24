//! The program behind the real system thread: the messages of Windows are sent to its
//! window while the main window steps without a screen. `system_session.rs` says the
//! same with a thread made up by the test, `ip-platform` tries the thread alone. Under
//! Wine this shows that the chain holds, not that real Windows sends these messages nor
//! how long it waits.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

mod common;
mod panel_bench;
mod windows_fake;

use std::fs;
use std::ptr;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::{OTHER, Scratch, add_profile};
use egui_kittest::kittest::Queryable;
use ip_app::SystemShell;
use ip_model::{HotkeyBinding, Listed};
use ip_ui::{AppState, Page, PanelFamily, PanelKey};
use panel_bench::{openings, turing_entry, with_turing};
use windows_fake::{Window, frame, play, to_the_end, until, wait};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SendMessageW, WM_ENDSESSION, WM_HOTKEY, WM_POWERBROADCAST,
};

/// Sends to the window of the system thread from a thread of its own, as Windows would,
/// and steps the main window until the answer has come.
fn send(window: &mut Window, message: u32, wparam: usize) {
    let sender = thread::spawn(move || {
        let name: Vec<u16> = "infopanel-rs.system\0".encode_utf16().collect();
        // SAFETY: NUL terminated name, and a message without pointers.
        unsafe {
            let target = FindWindowW(name.as_ptr(), ptr::null());
            assert!(!target.is_null(), "no window of the system thread");
            SendMessageW(target, message, wparam, 0);
        }
    });
    while !sender.is_finished() {
        frame(window);
    }
    sender.join().unwrap();
}

#[test]
#[ignore = "needs a Wine whose graphics driver can create the window: the runner has one"]
fn windows_is_answered_once_the_program_has_done_its_part() {
    let scratch = Scratch::new();
    let (bench, port) = with_turing("panel-a");
    let mut wiring = panel_bench::program(&scratch, &bench, |settings| {
        settings.multi_device.turing = true;
        let list = &mut settings.devices.turing;
        list.push(turing_entry("panel-a", "COM3"));
        // The first one registered, so its number is 1.
        settings.hotkey_bindings.push(Listed::Known(HotkeyBinding {
            modifier_keys: "Alt Control".to_owned(),
            key: "F1".to_owned(),
            device_type: "Turing".to_owned(),
            device_id: "panel-a".to_owned(),
            profile_guid: OTHER.parse().unwrap(),
            ..HotkeyBinding::default()
        }));
    });
    add_profile(&scratch.path().join("data"), "Other", "");
    wiring.shell = Arc::new(SystemShell);
    let key = PanelKey::new(PanelFamily::Turing, "panel-a", "COM3");
    let running = |state: &AppState| {
        let status = state.panels.status.get(&key);
        status.is_some_and(|status| status.running && status.frames_per_second > 0)
    };
    play(&wiring, |window, _| {
        until(window, "not running", running);
        // WM_HOTKEY, of the hotkey Windows was asked to register.
        send(window, WM_HOTKEY, 1);
        until(window, "not switched by the hotkey", |state| {
            let mut panels = state
                .settings
                .devices
                .turing
                .iter()
                .filter_map(Listed::known);
            panels.any(|panel| panel.base.profile_guid.to_string() == OTHER)
        });
        // PBT_APMSUSPEND
        send(window, WM_POWERBROADCAST, 4);
        let sent = port.sent().len();
        wait(window, Duration::from_millis(500));
        assert_eq!(port.sent().len(), sent, "ended before the answer");
        // PBT_APMRESUMEAUTOMATIC
        send(window, WM_POWERBROADCAST, 18);
        until(window, "not running again", |_| openings(&bench) == 2);
        until(window, "not running again", running);

        window.state_mut().state_mut().go_to(Page::Settings);
        window.run_steps(3);
        window.get_by_label("Show grid lines").click();
        frame(window);
        send(window, WM_ENDSESSION, 1);
        let saved = fs::read_to_string(scratch.path().join("data/settings.xml")).unwrap();
        assert!(saved.contains("<ShowGridLines>false<"), "{saved}");
        assert!(window.state().backend().finished());
        to_the_end(window);
    });
}
