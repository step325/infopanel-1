//! `data.json` samples written by `tools/oracle/libre-web`, which runs the serialization
//! code of LibreHardwareMonitor on a made up computer. Observed: the JSON shape, the
//! identifiers and the formatted numbers. Made up: the hardware and its values.
// Each test binary uses only part of this module.
#![allow(dead_code)]

use ip_sensors::libre::web::WebPage;
use ip_sensors::{Reading, SensorId};

/// The shape of 0.9.7-pre742 and later: `Raw*` are numbers.
pub const CURRENT: &str = include_str!("../data/libre_web_097.json");
/// The shape of 0.9.5 and 0.9.6: `Raw*` are texts in the culture of that PC.
pub const ITALIAN: &str = include_str!("../data/libre_web_096_it-IT.json");
pub const SWEDISH: &str = include_str!("../data/libre_web_096_sv-SE.json");
pub const RUSSIAN: &str = include_str!("../data/libre_web_096_ru-RU.json");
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
