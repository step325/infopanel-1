//! The shipped host, launched by the Windows launcher, with the two bundled plugins and,
//! in `IP_PLUGIN_FRAMEWORKS`, the one of `tools/oracle/plugin-frameworks`.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use ip_plugins::{
    HostEvent, HostManager, HostProgram, HostSpec, HostState, Notification, Timings,
    WindowsLauncher,
};

use super::{built, bundled, dist};

const PATIENCE: Duration = Duration::from_secs(90);
const STOPWATCH: &str = "infopanel-stopwatch";
const FRAMEWORKS: &str = "frameworks-plugin";

/// What the hosts have told so far.
#[derive(Default)]
struct Seen {
    running: BTreeSet<String>,
    plugins: BTreeSet<String>,
    updated: BTreeSet<String>,
    seconds: f32,
}

impl Seen {
    fn note(&mut self, event: HostEvent) {
        match event {
            HostEvent::State {
                key,
                state: HostState::Running,
            } => {
                self.running.insert(key);
            }
            HostEvent::Loaded { plugins, .. } => {
                self.plugins.extend(plugins.into_iter().map(|p| p.id));
            }
            HostEvent::Notification { notification, .. } => self.note_told(notification),
            other => println!("  {other:?}"),
        }
    }

    fn note_told(&mut self, notification: Notification) {
        match notification {
            Notification::SensorUpdate(batches) => {
                for batch in batches {
                    let entries = batch.updates.iter();
                    for entry in entries.filter(|e| e.entry_id == "seconds_total") {
                        let value = entry.sensor_value.as_ref().map_or(0.0, |v| v.value);
                        self.seconds = self.seconds.max(value);
                    }
                    self.updated.insert(batch.plugin_id);
                }
            }
            Notification::PluginError { plugin_id, message } => {
                println!("  PLUGIN ERROR {plugin_id}: {message}");
            }
            _ => {}
        }
    }

    fn until(&mut self, events: &Receiver<HostEvent>, wanted: impl Fn(&Self) -> bool) {
        let end = Instant::now() + PATIENCE;
        while !wanted(self) {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(event) = events.recv_timeout(left) else {
                panic!("not seen: {:?} {:?}", self.running, self.updated);
            };
            self.note(event);
        }
    }
}

#[test]
#[ignore = "needs the output of packaging/windows/build-dotnet.sh in IP_DIST"]
fn the_shipped_host_runs_the_bundled_plugins() {
    let third_party = built("IP_PLUGIN_FRAMEWORKS");
    let launcher = WindowsLauncher::new(HostProgram::beside(&dist())).unwrap();
    let (manager, events) = HostManager::new(Arc::new(launcher), Timings::default());
    let packages = bundled();
    for package in &packages {
        manager.add(package.host_spec(), true).unwrap();
    }
    manager
        .add(HostSpec::new(third_party, "frameworks"), true)
        .unwrap();
    let mut seen = Seen::default();
    seen.until(&events, |s| s.running.len() == packages.len() + 1);
    // Listed only if WPF, Windows Forms and ASP.NET were there for it.
    assert!(seen.plugins.contains(FRAMEWORKS), "{:?}", seen.plugins);
    assert!(seen.plugins.contains(STOPWATCH), "{:?}", seen.plugins);
    assert!(seen.plugins.contains("clock-plugin"), "{:?}", seen.plugins);
    let stopwatch = packages
        .iter()
        .find(|p| p.folder_name.ends_with("StopWatch"));
    let key = &stopwatch.unwrap().state_key;
    manager.invoke_action(key, STOPWATCH, "Start").unwrap();
    seen.until(&events, |s| {
        s.seconds > 0.0 && s.updated.contains("clock-plugin")
    });
    println!("loaded: {:?}", seen.plugins);
    println!("sending values: {:?}", seen.updated);
    assert!(manager.stop_all(PATIENCE));
}
