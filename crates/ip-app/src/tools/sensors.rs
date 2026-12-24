//! `--dump-sensors`: what the sources read now, to tell why an element shows nothing.

use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use ip_sensors::{BlockKey, Reading, SensorId, SensorStore, Snapshot, Value};

use super::log_of;
use crate::AppError;
use crate::app::Wiring;
use crate::sources::Sources;
use crate::startup::{self, Mode};

/// For the sensors to say what they have.
const SENSORS: Duration = Duration::from_secs(15);
/// Remote connections of HWiNFO looked at, the local one aside.
const REMOTES: i32 = 64;

/// The identity, as the profiles save it.
fn identity(id: &SensorId) -> String {
    match id {
        SensorId::HwInfo(key) => format!(
            "HWiNFO {}/{}/{}/{}",
            key.remote, key.id, key.instance, key.entry
        ),
        SensorId::Libre(id) => format!("Libre {id}"),
        SensorId::Plugin(id) => format!("Plugin {id}"),
        SensorId::Hwmon(id) => format!("Hwmon {id}"),
    }
}

fn line(id: &SensorId, reading: &Reading) -> String {
    let value = match &reading.value {
        Value::Number(numbers) => format!("{} {}", numbers.now, reading.unit),
        Value::Text(text) => text.to_string(),
        Value::Table(table) => format!("a table of {} rows", table.rows.len()),
    };
    let (id, name, kind) = (identity(id), &reading.name, &reading.kind);
    format!("{id}\t{name}\t{kind}\t{}", value.trim_end())
}

fn lines(snapshot: &Snapshot) -> Vec<String> {
    let blocks = std::iter::once(-1)
        .chain(1..=REMOTES)
        .map(BlockKey::HwInfo)
        .chain([BlockKey::Libre]);
    blocks
        .flat_map(|key| {
            let block = snapshot.block(&key);
            block
                .map(|(id, reading)| line(id, reading))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Writes to `out` one line per sensor, then how each source is.
pub fn dump_sensors(wiring: &Wiring, out: &mut dyn Write) -> Result<(), AppError> {
    let (store, _) = startup::open_store(&wiring.folders)?;
    let log = log_of(wiring, store.dir());
    let settings = startup::load_settings(&store, Mode::Tool, &log)?;
    let sensors = Arc::new(SensorStore::new());
    let program = &wiring.folders.program;
    let sources = Sources::start(&settings, program, wiring.demo_sensors, &sensors, &log);
    sources.wait_settled(&sensors, SENSORS);
    let read = lines(&sensors.snapshot());
    for line in &read {
        writeln!(out, "{line}")?;
    }
    if read.is_empty() {
        writeln!(out, "no sensor was read")?;
    }
    for status in sources.status_lines() {
        writeln!(out, "{status}")?;
    }
    sources.stop(&log);
    Ok(())
}
