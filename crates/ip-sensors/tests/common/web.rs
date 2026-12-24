//! `data.json` samples written by `tools/oracle/libre-web`, which runs the serialization
//! code of each LibreHardwareMonitor version on a made up computer. Observed: the JSON
//! shape, the identifiers and the formatted numbers. Made up: the hardware and its values.
// Each test binary uses only part of this module.
#![allow(dead_code)]

use ip_sensors::libre::web::WebPage;
use ip_sensors::{Reading, SensorId};

/// The shape of 0.9.7-pre742 and later: `Raw*` are numbers.
pub const CURRENT: &str = include_str!("../data/libre_web_097.json");
/// The shape of 0.9.5 and 0.9.6: no `Version`, `Raw*` are texts in the culture of that PC.
pub const ITALIAN: &str = include_str!("../data/libre_web_096_it-IT.json");
pub const SWEDISH: &str = include_str!("../data/libre_web_096_sv-SE.json");
pub const RUSSIAN: &str = include_str!("../data/libre_web_096_ru-RU.json");
/// The shape of 0.9.4: no `Version`, no `Raw*` and no `HardwareId`.
pub const OLDEST: &str = include_str!("../data/libre_web_094.json");
/// Memory, disk and network counters of 0.9.7-pre742: `Data` in GB, `SmallData` in MB.
pub const COUNTERS: &str = include_str!("../data/libre_web_097_counters.json");
/// The same computer after commit 677a3a56: everything is `Data`, in bytes. The space of the
/// disk comes from the converter of the library; the other factors are deduced from the diff.
pub const COUNTERS_BYTES: &str = include_str!("../data/libre_web_bytes_counters.json");
/// Every category of hardware switched off, with and without `Version`.
pub const NO_SENSORS: &str = include_str!("../data/libre_web_097_no_sensors.json");
pub const NO_SENSORS_096: &str = include_str!("../data/libre_web_096_no_sensors.json");
/// User, password and `Authorization` value, computed by .NET.
pub const BASIC: &str = include_str!("../data/libre_web_basic.tsv");

/// The readings of a page, by identifier.
pub fn readings(body: &str) -> Vec<(String, Reading)> {
    let (_, readings) = WebPage::parse(body).unwrap().into_readings(1);
    readings.into_iter().map(named).collect()
}

fn named((id, reading): (SensorId, Reading)) -> (String, Reading) {
    match id {
        SensorId::Libre(id) => (id.to_string(), reading),
        other => panic!("not a Libre id: {other:?}"),
    }
}
