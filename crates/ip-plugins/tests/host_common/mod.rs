//! A host manager on the in-memory host.

#![allow(dead_code)] // each test binary uses its own part
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use ip_plugins::fake::{FakeHost, FakeLauncher};
use ip_plugins::{HostEvent, HostManager, HostSpec, HostState, RestartPolicy, Timings};
use serde_json::{Value, json};

/// Long enough for anything that is going to happen.
pub const PATIENCE: Duration = Duration::from_secs(5);

pub fn timings() -> Timings {
    Timings {
        connect: Duration::from_secs(1),
        initialize: Duration::from_secs(5),
        loaded: Duration::from_millis(100),
        call: Duration::from_secs(5),
        shutdown: Duration::from_millis(300),
        exit: Duration::from_millis(300),
        poll: Duration::from_millis(10),
        restart: RestartPolicy {
            max_restarts: 3,
            first_delay: Duration::from_millis(10),
            healthy_after: Duration::from_secs(30),
        },
    }
}

pub fn spec(key: &str) -> HostSpec {
    HostSpec::new(format!("/plugins/{key}/{key}.dll"), key)
}

/// One plugin with an action, a whole number setting and an image.
pub fn plugins(id: &str) -> Value {
    json!([{
        "Id": id, "Name": "Test", "IsConfigurable": true,
        "Actions": [{"MethodName": "Start", "DisplayName": "Start"}],
        "ConfigProperties": [{"Key": "count", "Type": "Integer", "Value": 5}],
        "ImageDescriptors": [{"Id": "canvas", "Name": "Canvas", "Width": 4, "Height": 2,
            "MmfName": "first", "BufferSize": 80}],
    }])
}

pub fn containers(id: &str) -> Value {
    let entry = json!({"Id": "load", "Name": "Load", "Type": "sensor",
        "SensorValue": {"Value": 1.5}});
    json!({ id: [{"Id": "values", "Name": "Values", "Entries": [entry]}] })
}

pub struct Rig {
    pub manager: HostManager,
    pub events: Receiver<HostEvent>,
    pub launcher: Arc<FakeLauncher>,
    hosts: Receiver<FakeHost>,
}

pub fn rig_with(timings: Timings) -> Rig {
    let (launcher, hosts) = FakeLauncher::new();
    let launcher = Arc::new(launcher);
    let (manager, events) = HostManager::new(launcher.clone(), timings);
    Rig {
        manager,
        events,
        launcher,
        hosts,
    }
}

pub fn rig() -> Rig {
    rig_with(timings())
}

impl Rig {
    pub fn next_host(&self) -> FakeHost {
        self.hosts.recv_timeout(PATIENCE).unwrap()
    }

    /// No host is launched within `wait`.
    pub fn no_host_within(&self, wait: Duration) -> bool {
        self.hosts.recv_timeout(wait).is_err()
    }

    /// The events up to and including the first one `wanted` accepts.
    pub fn until(&self, wanted: impl Fn(&HostEvent) -> bool) -> Vec<HostEvent> {
        let end = Instant::now() + PATIENCE;
        let mut seen = Vec::new();
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(event) = self.events.recv_timeout(left) else {
                panic!("event not seen among {seen:?}");
            };
            let found = wanted(&event);
            seen.push(event);
            if found {
                return seen;
            }
        }
    }

    pub fn until_state(&self, wanted: impl Fn(&HostState) -> bool) -> Vec<HostEvent> {
        self.until(|event| matches!(event, HostEvent::State { state, .. } if wanted(state)))
    }

    pub fn until_running(&self) -> Vec<HostEvent> {
        self.until_state(|state| *state == HostState::Running)
    }

    /// Loads the plugin `id` on the next host launched.
    pub fn serve(&self, id: &str) -> FakeHost {
        let mut host = self.next_host();
        assert!(host.serve_initialize(plugins(id), containers(id)));
        self.until_running();
        host
    }

    /// Starts one host with the plugin `id`, under the key `id`.
    pub fn start(&self, id: &str) -> FakeHost {
        self.manager.add(spec(id), true).unwrap();
        self.serve(id)
    }
}
