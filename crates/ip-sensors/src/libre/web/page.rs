//! One answer of the server, turned into the lists and values of the helper.

use std::collections::HashMap;
use std::sync::Arc;

use super::WebError;
use super::data;
use super::kind::{hardware_kind, rank};
use super::number::number;
use super::tree::Node;
use crate::libre::message::Values;
use crate::libre::{Catalog, LibreHardware, LibreSensor};
use crate::{Reading, SensorId};

/// Characters kept of the version the server declares.
const VERSION_WIDTH: usize = 32;
/// The releases that declare no version and have no raw values either.
const UNDECLARED_OLD: &str = "0.9.4 or earlier";
/// The icon of the node of the computer, the same in every release.
const COMPUTER_ICON: &str = "images_icon/computer.png";

/// What one `data.json` holds. The name of the computer is not part of it.
#[derive(Debug, Default)]
pub struct WebPage {
    /// Version of the external program; `None` before 0.9.7, which does not declare it.
    pub version: Option<String>,
    hardware: Vec<LibreHardware>,
    /// Each sensor with its value, minimum and maximum.
    sensors: Vec<(LibreSensor, [Option<f32>; 3])>,
    places: HashMap<Arc<str>, usize>,
    /// Whether the `Data` sensors are in bytes.
    in_bytes: bool,
}

impl WebPage {
    /// Reads the text of `data.json`.
    pub fn parse(body: &str) -> Result<Self, WebError> {
        // The reason of serde is not kept: it can quote the name of the computer.
        let mut root: Node =
            serde_json::from_str(body).map_err(|_| WebError::Format("it is not its JSON"))?;
        let version = root.version.take();
        let computer = root.children.iter().find(|c| c.image == COMPUTER_ICON);
        // Whether the node of the computer has nothing under it, if it is there.
        let bare = computer.map(|c| c.children.is_empty());
        let mut page = Self {
            version: version.map(|v| v.chars().take(VERSION_WIDTH).collect()),
            ..Self::default()
        };
        for child in root.children {
            page.take(child, None)?;
        }
        // Not every release declares a version, and with every category of hardware switched
        // off there are no sensors. Open Hardware Monitor serves the same node of the
        // computer without identifiers: without sensors, nothing unknown may be under it.
        let known_empty = bare.is_some_and(|bare| bare || !page.hardware.is_empty());
        if page.sensors.is_empty() && !known_empty {
            return Err(WebError::Format("there is no tree of sensors"));
        }
        if page.in_bytes {
            data::restore(&mut page.sensors, &page.hardware);
        }
        page.sort();
        Ok(page)
    }

    /// The hardware and sensors, and their readings in the order of the C# lists.
    pub fn into_readings(self, generation: u64) -> (Catalog, Vec<(SensorId, Reading)>) {
        let values = self.sensors.iter().enumerate();
        let values = values
            .map(|(at, (_, [now, min, max]))| Values(at, *now, *min, *max))
            .collect();
        let catalog = Catalog {
            generation,
            hardware: self.hardware,
            sensors: self.sensors.into_iter().map(|(sensor, _)| sensor).collect(),
        };
        let readings = catalog.readings(values);
        (catalog, readings)
    }

    /// One node and what is under it. The sub hardware is taken before the sensors of its
    /// owner, as the helper does.
    fn take(&mut self, mut node: Node, owner: Option<usize>) -> Result<(), WebError> {
        let children = std::mem::take(&mut node.children);
        let owner = match node.sensor_id.take() {
            Some(id) => return self.sensor(id.into(), node, owner),
            None => match node.hardware_id.take() {
                Some(id) => Some(self.part(id.into(), node, owner)),
                None => owner,
            },
        };
        let (parts, rest): (Vec<_>, Vec<_>) =
            children.into_iter().partition(|c| c.hardware_id.is_some());
        for child in parts.into_iter().chain(rest) {
            self.take(child, owner)?;
        }
        Ok(())
    }

    fn part(&mut self, id: Arc<str>, node: Node, parent: Option<usize>) -> usize {
        let kind = hardware_kind(&node.image, &id).into();
        let name = node.text.into();
        self.hardware.push(LibreHardware {
            id,
            name,
            kind,
            parent,
        });
        self.hardware.len() - 1
    }

    fn sensor(&mut self, id: Arc<str>, node: Node, owner: Option<usize>) -> Result<(), WebError> {
        // Asked first: the versions without raw values have no hardware identifiers either.
        let Some(value) = node.value.as_deref() else {
            let version = self.version.as_deref().unwrap_or(UNDECLARED_OLD);
            return Err(WebError::TooOld(version.to_owned()));
        };
        let (Some(kind), Some(hardware)) = (node.kind.as_deref(), owner) else {
            return Err(WebError::Format("a sensor has no type or no hardware"));
        };
        let owner_kind = self.hardware.get(hardware).map(|h| &*h.kind);
        self.in_bytes |=
            kind == "Data" && data::counts_bytes(&node, owner_kind.unwrap_or_default());
        let numbers = [
            number(value),
            node.min.as_deref().and_then(number),
            node.max.as_deref().and_then(number),
        ];
        // The last part of the identifier is `ISensor.Index`.
        let index = id.rsplit('/').next().and_then(|last| last.parse().ok());
        let sensor = LibreSensor {
            id: Arc::clone(&id),
            name: node.text.into(),
            kind: kind.into(),
            hardware,
            index: index.unwrap_or_default(),
        };
        // As the C# dictionary: a repeated one keeps its place and the last sensor.
        match self.places.get(&id) {
            Some(&at) => self.sensors[at] = (sensor, numbers),
            None => {
                self.places.insert(id, self.sensors.len());
                self.sensors.push((sensor, numbers));
            }
        }
        Ok(())
    }

    /// `GetOrderedList`: by hardware type, then by sensor index; stable.
    fn sort(&mut self) {
        let hardware = &self.hardware;
        self.sensors.sort_by_key(|(sensor, _)| {
            let kind = hardware.get(sensor.hardware).map(|h| &*h.kind);
            (rank(kind.unwrap_or_default()), sensor.index)
        });
        self.places.clear();
    }
}
