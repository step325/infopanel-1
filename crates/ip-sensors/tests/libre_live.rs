//! The real helper, when it was built: run by hand.
//!
//! `IP_LIBRE_HELPER=<dir>/InfoPanel.Sensors.Libre.dll cargo test -p ip-sensors --test
//! libre_live -- --ignored --nocapture`. The assembly is run through `dotnet`.
//!
//! With the real library it needs Windows: on Linux the library does not open (it asks for
//! `MonoPosixHelper`, and with that in place its PawnIO support throws). Set
//! `IP_LIBRE_SIMULATE=1` to run the helper with its made up computer, which tries the whole
//! chain between the real helper and this client anywhere.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

use std::collections::BTreeMap;
use std::env;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ip_sensors::libre::{HelperCommand, LibreService, LibreSettings, LibreState};
use ip_sensors::{BlockKey, SensorStore};

const PATIENCE: Duration = Duration::from_secs(60);

#[test]
#[ignore = "needs the built helper in IP_LIBRE_HELPER"]
fn the_real_helper_publishes_sensors_and_stops() {
    let assembly = env::var("IP_LIBRE_HELPER").unwrap();
    let mut command = HelperCommand::new("dotnet").arg(assembly);
    if env::var_os("IP_LIBRE_SIMULATE").is_some() {
        command = command.arg("--simulate");
    }
    let store = Arc::new(SensorStore::new());
    let settings = LibreSettings::default();
    let service = LibreService::start(command, settings, Arc::clone(&store)).unwrap();
    let start = Instant::now();
    while store.snapshot().block(&BlockKey::Libre).count() == 0 {
        assert!(start.elapsed() < PATIENCE, "{:?}", service.status());
        thread::sleep(Duration::from_millis(100));
    }

    let first = store.snapshot().block(&BlockKey::Libre).count();
    let mut kinds = BTreeMap::new();
    for (_, reading) in store.snapshot().block(&BlockKey::Libre) {
        *kinds.entry(reading.kind.to_string()).or_insert(0) += 1;
    }
    println!("status: {:?}", service.status().state);
    println!("sensors: {first} {kinds:?}");
    service.set_storage(false);
    thread::sleep(Duration::from_secs(5));
    let without_disks = store.snapshot().block(&BlockKey::Libre).count();
    println!("sensors with the disks off: {without_disks}");
    println!("last error: {:?}", service.status().last_error);
    assert!(without_disks <= first);
    assert!(matches!(service.status().state, LibreState::Running { .. }));
    assert_eq!(service.status().restarts, 0);

    let asked = Instant::now();
    service.stop(PATIENCE).unwrap();
    println!("stopped in {:?}", asked.elapsed());
}
