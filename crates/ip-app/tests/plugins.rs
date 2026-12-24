//! The plugins in the running program, on hosts in memory: which are started, what they
//! publish and draw, what the plugins page asks of them and what is installed. The
//! nearest tests are those of `ip-plugins`, which know nothing of the program, and
//! `plugins.rs` of `ip-ui`, where nothing answers the page.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod plugin_bench;
mod windows_fake;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use common::{Scratch, logged};
use egui_kittest::kittest::Queryable;
use ip_frame::PixelFormat;
use ip_ui::Page;
use plugin_bench::{FakeSystem, alone, archive, card, items, program, running, said};
use windows_fake::{Seen, Window, frame, play, until, wait};

const FACE: &str = "<DisplayItem xsi:type=\"HttpImageDisplayItem\"><Name>face</Name><X>0</X>\
    <Y>0</Y><SensorType>Plugin</SensorType><PluginSensorId>/stopwatch/values/face\
    </PluginSensorId><Width>40</Width><Height>20</Height></DisplayItem>";
const CLOCK_SWITCH: &str = "Enabled";

/// The line of `plugins.bin` for a bundled plugin, as the original writes it.
fn line(name: &str) -> String {
    let dll = Path::new("plugins").join(name).join(format!("{name}.dll"));
    format!("{}\r\n", dll.display())
}

fn switch(window: &mut Window, at: usize) {
    window.run_steps(2);
    let switches = window.query_all_by_label(CLOCK_SWITCH).collect::<Vec<_>>();
    switches[at].click();
    drop(switches);
    frame(window);
}

/// Pictures of the overlay window until its pixel at 10, 10 is red, or is no longer.
fn drawn(window: &mut Window, seen: &Seen, wanted: bool) {
    let started = Instant::now();
    loop {
        frame(window);
        let picture = seen.picture();
        let at = 10 * picture.stride() + 10 * 4;
        let red = match picture.format() {
            PixelFormat::Bgra8888 => [0, 0, 255, 255],
            _ => [255, 0, 0, 255],
        };
        if (picture.data()[at..at + 4] == red) == wanted {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "not drawn");
    }
}

/// 01-19, 01-24, 03-23, 03-55, P08-02, P08-25: only the plugins that are on get a host;
/// their entries reach the sensor tree and their image the picture of the profile.
#[test]
fn the_plugins_that_are_on_are_started_and_reach_the_tree_and_the_picture() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(
        &scratch,
        &system,
        &["InfoPanel.Extras", "InfoPanel.StopWatch"],
    );
    items(&scratch, FACE);
    let states = scratch.path().join("data/plugins.bin");
    fs::write(&states, line("InfoPanel.StopWatch")).unwrap();
    play(&wiring, |window, seen| {
        seen.opened();
        running(window, "InfoPanel.Extras");
        let state = window.state().state();
        assert!(!card(state, "InfoPanel.StopWatch").unwrap().enabled);
        assert_eq!(said(&system.said, "InfoPanel.StopWatch"), [""; 0]);
        window.state_mut().state_mut().go_to(Page::Plugins);
        switch(window, 1);
        running(window, "InfoPanel.StopWatch");
        assert_eq!(fs::read_to_string(&states).unwrap(), "");
        drawn(window, seen, true);
        until(window, "rows", |state| state.sensors.plugins.len() == 6);
        let rows = &window.state().state().sensors.plugins;
        let row = |id: &str| rows.iter().find(|row| row.id == id).unwrap();
        assert_eq!(row("/stopwatch/values/load").unit, "%");
        let table = row("/stopwatch/values/table");
        assert!(table.is_table);
        assert_eq!(table.table_format.as_deref(), Some("0:80"));
        switch(window, 1);
        until(window, "off", |state| {
            card(state, "InfoPanel.StopWatch").is_some_and(|card| card.modules.is_empty())
        });
        assert_eq!(
            fs::read_to_string(&states).unwrap(),
            line("InfoPanel.StopWatch")
        );
        until(window, "rows gone", |state| {
            state.sensors.plugins.len() == 3
        });
    });
    // 01-12: closing the program stops every host.
    let extras = said(&system.said, "InfoPanel.Extras");
    assert_eq!(extras, ["InitializeAsync", "ShutdownAsync"]);
}

/// P08-33, P08-35, P08-39, P08-41: a button, a setting and "Reload" of the page reach
/// the host, and an error of the plugin is shown.
#[test]
fn a_button_a_setting_and_reload_reach_the_host() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    let asked = |method: &str| {
        let all = said(&system.said, "InfoPanel.StopWatch");
        all.iter().filter(|one| *one == method).count()
    };
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        window.state_mut().state_mut().go_to(Page::Plugins);
        window.run_steps(2);
        window.get_by_label("Start stopwatch").click();
        until(window, "action", |_| asked("InvokeActionAsync") == 1);
        // The host answers the button with an error of the plugin.
        wait(window, Duration::from_millis(300));
        assert!(window.query_all_by_label_contains("no clock at").count() > 0);
        window.get_by_label("Show seconds").click();
        until(window, "setting", |_| asked("ApplyConfigAsync") == 1);
        wait(window, Duration::from_millis(700));
        let state = window.state().state();
        let module = &card(state, "InfoPanel.StopWatch").unwrap().modules[0];
        assert_eq!(module.config_properties[0].value, true);
        assert!(card(state, "InfoPanel.StopWatch").unwrap().usage.is_some());
        window.get_by_label("Reload").click();
        until(window, "reload", |_| asked("InitializeAsync") == 2);
        running(window, "InfoPanel.StopWatch");
        assert_eq!(asked("ShutdownAsync"), 1);
    });
    let params = system.said.lock().unwrap();
    let setting = params
        .iter()
        .find(|(_, method, _)| method == "ApplyConfigAsync");
    assert_eq!(
        setting.unwrap().2.to_string(),
        "[\"stopwatch\",\"seconds\",true]"
    );
    let log = logged(&wiring.folders.logs);
    assert!(log.contains("no clock at http://host/x?***"), "{log}");
    assert!(!log.contains("secret"), "{log}");
}

/// P08-36: what a global shortcut and the suspend of the system will call: a
/// button is pressed, the hosts leave and come back.
#[test]
fn a_shortcut_presses_a_button_and_a_suspend_stops_the_hosts_until_the_resume() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &["InfoPanel.StopWatch"]);
    let asked = || said(&system.said, "InfoPanel.StopWatch");
    play(&wiring, |window, _| {
        running(window, "InfoPanel.StopWatch");
        let backend = window.state_mut().backend_mut();
        backend.plugin_shortcut("StopWatch", "Start");
        until(window, "shortcut", |_| {
            asked().iter().any(|one| one == "InvokeActionAsync")
        });
        window.state_mut().backend_mut().suspend_plugins();
        until(window, "stopped", |state| {
            card(state, "InfoPanel.StopWatch").is_some_and(|card| card.modules.is_empty())
        });
        assert_eq!(asked().last().unwrap(), "ShutdownAsync");
        window.state_mut().backend_mut().resume_plugins();
        running(window, "InfoPanel.StopWatch");
    });
    let starts = asked().into_iter().filter(|one| one == "InitializeAsync");
    assert_eq!(starts.count(), 2);
}

/// P08-03: an archive left in the folder of the added plugins is installed at the start,
/// before the search, and is not kept (`PluginMonitor.cs:82-99`).
#[test]
fn an_archive_left_in_the_folder_is_installed_at_the_start() {
    let _turn = alone();
    let scratch = Scratch::new();
    let system = FakeSystem::new();
    let wiring = program(&scratch, &system, &[]);
    let zip = scratch.path().join("data/plugins/InfoPanel.Clock.zip");
    fs::create_dir_all(zip.parent().unwrap()).unwrap();
    fs::write(&zip, archive("InfoPanel.Clock")).unwrap();
    play(&wiring, |window, _| running(window, "InfoPanel.Clock"));
    assert!(!zip.exists());
}
