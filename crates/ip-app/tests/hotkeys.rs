//! The global hotkeys behind the program (05-17, 10-30, 10-31, 10-33): registered from
//! the settings and again when they change, those refused told to the page, and what a
//! press does. The nearest tests are `a_combination_the_system_refuses_is_told_once`
//! (`ip-ui`) and `a_shortcut_presses_a_button` (`plugins_end.rs`), neither of which goes
//! through a system thread.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod fake_shell;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use common::{DEMO, OTHER, Scratch, add_profile, wiring};
use egui_kittest::kittest::Queryable;
use fake_shell::FakeShell;
use ip_app::app::Wiring;
use ip_model::{HotkeyBinding, Listed, Settings, Shortcut, ThermalrightDevice, write_settings};
use ip_platform::{Hotkey, HotkeyAction, Refused, StopwatchAction, SystemEvent};
use ip_ui::Page;
use plugin_bench::{FakeSystem, running, said};
use windows_fake::{Window, alone, play, until, wait};

/// Control, Alt and no repetition, as `RegisterHotKey` takes them.
const CONTROL_ALT: u32 = 0x0001 | 0x0002 | 0x4000;
const F1: u32 = 0x70;
const F2: u32 = 0x71;
const F3: u32 = 0x72;

/// A panel that is off, showing the demo profile; a hotkey that gives it the other; one
/// that starts the stopwatch.
fn settings(scratch: &Scratch) {
    let mut settings = Settings::default();
    let mut panel = ThermalrightDevice::default();
    panel.base.device_id = "panel".to_owned();
    panel.base.enabled = false;
    panel.base.profile_guid = DEMO.parse().unwrap();
    settings.devices.thermalright.push(Listed::Known(panel));
    settings.hotkey_bindings.push(Listed::Known(HotkeyBinding {
        modifier_keys: "Alt Control".to_owned(),
        key: "F1".to_owned(),
        device_type: "Thermalright".to_owned(),
        device_id: "panel".to_owned(),
        profile_guid: OTHER.parse().unwrap(),
        ..HotkeyBinding::default()
    }));
    settings.stopwatch.start = Shortcut {
        modifiers: "Alt Control".to_owned(),
        key: "F2".to_owned(),
    };
    let file = scratch.path().join("data/settings.xml");
    fs::write(file, write_settings(&settings)).unwrap();
}

fn program(scratch: &Scratch, shell: &FakeShell) -> Wiring {
    let mut wiring = wiring(scratch);
    wiring.shell = Arc::new(shell.clone());
    add_profile(&scratch.path().join("data"), "Other", "");
    settings(scratch);
    wiring
}

fn switch() -> HotkeyAction {
    HotkeyAction::ShowProfile {
        device_type: "Thermalright".to_owned(),
        device_id: "panel".to_owned(),
        profile: OTHER.parse().unwrap(),
    }
}

/// Frames until the thread has been given `count` registrations; the last of them.
fn registered(window: &mut Window, shell: &FakeShell, count: usize) -> Vec<Hotkey> {
    until(window, "not registered", |_| {
        shell.hotkeys.lock().unwrap().len() >= count
    });
    let asked = shell.hotkeys.lock().unwrap();
    assert_eq!(asked.len(), count, "{asked:?}");
    asked[count - 1].clone()
}

fn chords(hotkeys: &[Hotkey]) -> Vec<(u32, u32)> {
    hotkeys
        .iter()
        .map(|h| (h.modifiers, h.virtual_key))
        .collect()
}

/// UI-78, UI-91, 10-33.
#[test]
fn the_hotkeys_of_the_settings_are_registered_and_the_refused_ones_are_told() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::with_icon();
    let wiring = program(&scratch, &shell);
    play(&wiring, |window, _| {
        let first = registered(window, &shell, 1);
        assert_eq!(chords(&first), [(CONTROL_ALT, F1), (CONTROL_ALT, F2)]);
        assert_eq!(first[0].action, switch());
        let start = HotkeyAction::Stopwatch(StopwatchAction::Start);
        assert_eq!(first[1].action, start);
        shell.tell(window, SystemEvent::HotkeysRegistered(Vec::new()));
        // A change of something else registers nothing again.
        window
            .state_mut()
            .state_mut()
            .settings
            .editor
            .selected_item_color = "#000000".into();
        wait(window, Duration::from_millis(400));
        assert_eq!(shell.hotkeys.lock().unwrap().len(), 1);
        let state = window.state_mut().state_mut();
        if let Some(Listed::Known(binding)) = state.settings.hotkey_bindings.first_mut() {
            binding.key = "F3".to_owned();
        }
        let second = registered(window, &shell, 2);
        assert_eq!(chords(&second)[0], (CONTROL_ALT, F3));
        let refused = Refused {
            hotkey: second[0].clone(),
            code: 1409,
        };
        shell.tell(window, SystemEvent::HotkeysRegistered(vec![refused]));
        window.state_mut().state_mut().go_to(Page::UsbPanels);
        window.run_steps(3);
        window.get_by_label("Global Hotkeys").click();
        window.run_steps(3);
        let marked = window.query_all_by_label_contains("(not registered)");
        assert_eq!(marked.count(), 1, "the refused one alone");
    });
    assert!(
        shell.ended.load(std::sync::atomic::Ordering::SeqCst),
        "released"
    );
}

/// 05-17, 06-29, 07-12, 10-30: the panel is given the profile and the settings keep it.
#[test]
fn a_hotkey_of_a_panel_shows_its_profile_on_it() {
    let _turn = alone();
    let scratch = Scratch::new();
    let shell = FakeShell::with_icon();
    let wiring = program(&scratch, &shell);
    let file = scratch.path().join("data/settings.xml");
    play(&wiring, |window, _| {
        registered(window, &shell, 1);
        shell.tell(window, SystemEvent::Hotkey(switch()));
        until(window, "not switched", |state| {
            let panel = state.settings.devices.thermalright.iter();
            let mut known = panel.filter_map(Listed::known);
            known.any(|panel| panel.base.profile_guid.to_string() == OTHER)
        });
        until(window, "not saved", |_| {
            let text = fs::read_to_string(&file).unwrap_or_default();
            text.contains(&format!(
                "<ProfileGuid>{OTHER}</ProfileGuid>\n      <Rotation"
            )) || text.matches(OTHER).count() == 2
        });
    });
}

/// P08-36, 10-31.
#[test]
fn a_hotkey_of_the_stopwatch_presses_its_button() {
    let _turn = plugin_bench::alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let shell = FakeShell::with_icon();
    // The fake host names its plugin after the folder; an added one may have any name,
    // so this one has the identifier of the bundled stopwatch.
    let folder = "InfoPanel.infopanel-stopwatch";
    let mut wiring = plugin_bench::program(&scratch, &system, &[]);
    plugin_bench::plugin_folder(&wiring.folders.plugins.join(folder), folder);
    wiring.shell = Arc::new(shell.clone());
    play(&wiring, |window, _| {
        running(window, folder);
        let start = HotkeyAction::Stopwatch(StopwatchAction::Start);
        shell.tell(window, SystemEvent::Hotkey(start));
        until(window, "not pressed", |_| {
            said(&system.said, folder)
                .iter()
                .any(|one| one == "InvokeActionAsync")
        });
    });
}
