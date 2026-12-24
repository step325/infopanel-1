//! What the sensor sources publish, as the trees of the Design page want it.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use ip_editor::HwInfoRow;
use ip_model::Settings;
use ip_sensors::hwinfo::HwInfoStatus;
use ip_sensors::{BlockKey, Reading, SensorId, Snapshot, pawnio};
use ip_ui::AppState;

use super::Program;

/// How often the lists are read, the pace of HWiNFO.
const EVERY: Duration = Duration::from_millis(500);

/// The rows of the HWiNFO tree (`ip_editor::hwinfo_rows`, from the readings): those of
/// each connection in the order of HWiNFO, without those of an unknown group.
fn rows(snapshot: &Snapshot, status: &HwInfoStatus) -> Vec<HwInfoRow> {
    let groups: HashMap<(i32, u32, u32), &str> = status
        .groups
        .iter()
        .map(|group| ((group.remote, group.id, group.instance), &*group.name))
        .collect();
    let row = |id: &SensorId, reading: &Reading| {
        let SensorId::HwInfo(found) = id else {
            return None;
        };
        let group = groups.get(&(found.remote, found.id, found.instance))?;
        Some(HwInfoRow {
            remote: found.remote,
            id: found.id,
            instance: found.instance,
            entry: found.entry,
            group: (*group).to_owned(),
            name: reading.name.to_string(),
            kind: reading.kind.to_string(),
            unit: reading.unit.to_string(),
        })
    };
    let mut found = Vec::new();
    for connection in &status.connections {
        let block = BlockKey::HwInfo(connection.remote);
        let readings = snapshot.block(&block);
        found.extend(readings.filter_map(|(id, reading)| row(id, reading)));
    }
    found
}

/// Whether the driver is missing or too old.
pub(super) fn lacking(status: pawnio::Status) -> bool {
    !status.is_installed() || status.needs_update()
}

/// The driver LibreHardwareMonitor wants and the computer does not have, for the
/// question the original asks at its start. Another LibreHardwareMonitor reads through
/// its own.
pub(super) fn driver_to_ask_about(
    settings: &Settings,
    status: pawnio::Status,
) -> Option<pawnio::Status> {
    let sensors = &settings.sensors;
    let helper =
        sensors.libre_hardware_monitor && sensors.libre_hardware_monitor_external.is_none();
    (helper && lacking(status)).then_some(status)
}

impl Program {
    /// The driver found missing may be installed while the program runs: the helper,
    /// which reads it at its start, is started again.
    pub(super) fn watch_driver(&mut self) {
        if !self.driver_lacking || self.hardware.pawnio().is_none_or(lacking) {
            return;
        }
        self.driver_lacking = false;
        if let Some(sources) = &mut self.sources {
            sources.driver_arrived(&self.log);
        }
    }

    /// Fills the lists and the values of the state.
    pub(super) fn read_sensors(&mut self, state: &mut AppState, now: Instant) {
        if self.sensors_read.is_some_and(|at| now < at + EVERY) {
            return;
        }
        self.watch_driver();
        let Some(sources) = &self.sources else {
            return;
        };
        self.sensors_read = Some(now);
        let status = sources.hwinfo_status();
        let snapshot = self.sensors.snapshot();
        state.sensors.hwinfo = rows(&snapshot, &status);
        state.sensors.connections = status.connections;
        let catalog = sources.libre_catalog();
        state.sensors.libre_note = sources.libre_trouble();
        state.sensors.plugins = self.plugins.rows(&snapshot);
        state.sensors.libre = catalog.map(|found| (*found).clone()).unwrap_or_default();
        state.sensors.readings = snapshot;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ip_editor::hwinfo_rows;
    use ip_sensors::hwinfo::{CodePage, FakeSource, Monitor, parse};
    use ip_sensors::{HwInfoKey, SensorStore};

    use ip_model::Settings;
    use ip_sensors::pawnio::Status;

    use super::{driver_to_ask_about, rows};

    const SAMPLE: &[u8] = include_bytes!("../../../ip-sensors/tests/data/hwinfo_sample.bin");

    /// The nearest, `sensor_sources.rs` of ip-editor, builds the rows from the memory
    /// of HWiNFO; here they come from what the reader publishes and must be the same.
    #[test]
    fn the_rows_made_from_the_readings_are_those_of_the_memory() {
        let source = FakeSource::new();
        source.set(HwInfoKey::LOCAL, SAMPLE.to_vec());
        let store = Arc::new(SensorStore::new());
        let mut monitor = Monitor::new(source, store.clone());
        monitor.tick();
        let Ok(layout) = parse(SAMPLE, CodePage::default()) else {
            unreachable!("the block the C# reader read");
        };
        let mut expected = hwinfo_rows(&layout, HwInfoKey::LOCAL);
        // A key repeated in the memory is one reading, as in the dictionary of the C#.
        let mut seen = std::collections::HashSet::new();
        expected.retain(|row| seen.insert((row.id, row.instance, row.entry)));
        assert!(!expected.is_empty());
        assert_eq!(rows(&store.snapshot(), &monitor.status()), expected);
    }

    /// UI-09: the question of the start is raised only where LibreHardwareMonitor would
    /// miss its driver (`App.xaml.cs:381-385, 511-515`, read, not observed).
    #[test]
    fn the_driver_is_asked_about_only_when_the_source_wants_it() {
        let mut settings = Settings::default();
        let old = Status::from_display_version(Some("1.0.0.0"));
        let recent = Status::from_display_version(Some("2.1.0.0"));
        settings.sensors.libre_hardware_monitor = false;
        assert_eq!(driver_to_ask_about(&settings, Status::NotInstalled), None);
        settings.sensors.libre_hardware_monitor = true;
        assert_eq!(driver_to_ask_about(&settings, old), Some(old));
        assert_eq!(driver_to_ask_about(&settings, recent), None);
        assert_eq!(
            driver_to_ask_about(&settings, Status::NotInstalled),
            Some(Status::NotInstalled)
        );
        settings.sensors.libre_hardware_monitor_external = Some("nas:8085".to_owned());
        assert_eq!(driver_to_ask_about(&settings, Status::NotInstalled), None);
    }
}
