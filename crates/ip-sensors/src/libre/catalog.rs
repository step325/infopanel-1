//! The hardware and sensors the helper found.

use std::sync::Arc;

use serde::Deserialize;

use super::message::Values;
use super::unit_for;
use crate::{Numbers, Reading, SensorId, Value};

/// One piece of hardware.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LibreHardware {
    /// `IHardware.Identifier`.
    pub id: Arc<str>,
    /// Name given by the library.
    pub name: Arc<str>,
    /// Name of the `HardwareType`, for example `Cpu`.
    #[serde(rename = "type")]
    pub kind: Arc<str>,
    /// Position in [`Catalog::hardware`] of the hardware this one is part of.
    pub parent: Option<usize>,
}

/// One sensor.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LibreSensor {
    /// `ISensor.Identifier`, unchanged: the `LibreSensorId` of the profiles.
    pub id: Arc<str>,
    /// Name given by the library.
    pub name: Arc<str>,
    /// Name of the `SensorType`, for example `Temperature`.
    #[serde(rename = "type")]
    pub kind: Arc<str>,
    /// Position of its hardware in [`Catalog::hardware`].
    #[serde(rename = "hw")]
    pub hardware: usize,
    /// `ISensor.Index`.
    pub index: i32,
}

/// Everything found, the sensors in the order of the C# lists: by hardware type, then by
/// sensor index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    /// Grows every time the helper sends a new list; values refer to one list.
    pub generation: u64,
    /// The hardware, each owner before its parts.
    pub hardware: Vec<LibreHardware>,
    /// The sensors.
    pub sensors: Vec<LibreSensor>,
}

impl Catalog {
    /// The readings of one round of values, in catalog order. Entries that point outside
    /// the list are dropped. A number the library does not have reads 0, as in C#.
    pub(crate) fn readings(&self, mut values: Vec<Values>) -> Vec<(SensorId, Reading)> {
        values.sort_by_key(|entry| entry.0);
        let number = |value: Option<f32>| value.map_or(0.0, f64::from);
        values
            .into_iter()
            .filter_map(|Values(at, now, min, max)| {
                let sensor = self.sensors.get(at)?;
                let reading = Reading {
                    name: Arc::clone(&sensor.name),
                    kind: Arc::clone(&sensor.kind),
                    unit: Arc::from(unit_for(&sensor.kind)),
                    value: Value::Number(Numbers {
                        now: number(now),
                        min: number(min),
                        max: number(max),
                        average: None,
                    }),
                };
                Some((SensorId::Libre(Arc::clone(&sensor.id)), reading))
            })
            .collect()
    }
}
