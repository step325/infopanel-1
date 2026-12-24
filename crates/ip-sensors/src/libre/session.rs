//! One run of the helper: its lines, turned into the readings of the store.

use std::sync::Arc;

use super::message::Message;
use super::{Catalog, PROTOCOL};
use crate::{BlockKey, SensorStore};

/// Characters kept of an error reported by the helper.
const ERROR_WIDTH: usize = 300;

/// What a line meant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Not a message, or not one that can be used now.
    Ignored,
    /// The helper introduced itself.
    Hello {
        /// Version of LibreHardwareMonitorLib.
        version: String,
        /// Whether it runs as administrator.
        elevated: bool,
    },
    /// A catalog or a round of values was taken.
    Progress,
    /// The helper speaks this other protocol version.
    Incompatible(u32),
    /// The helper reported an error.
    Reported(String),
}

/// What is known of the current run.
#[derive(Debug, Default)]
pub struct Session {
    greeted: bool,
    catalog: Option<Arc<Catalog>>,
}

impl Session {
    /// The last list of hardware and sensors.
    pub fn catalog(&self) -> Option<Arc<Catalog>> {
        self.catalog.clone()
    }

    /// Takes one line, publishing into `store` the values it carries. Anything before the
    /// hello, and values of a list that is not the current one, are ignored.
    pub fn handle(&mut self, line: &str, store: &SensorStore) -> Outcome {
        let Some(message) = Message::parse(line) else {
            return Outcome::Ignored;
        };
        match message {
            Message::Hello(hello) => {
                if hello.proto != PROTOCOL {
                    return Outcome::Incompatible(hello.proto);
                }
                self.greeted = true;
                Outcome::Hello {
                    version: hello.lhm,
                    elevated: hello.elevated,
                }
            }
            _ if !self.greeted => Outcome::Ignored,
            Message::Catalog(list) => {
                self.catalog = Some(Arc::new(Catalog {
                    generation: list.generation,
                    hardware: list.hw,
                    sensors: list.s,
                }));
                Outcome::Progress
            }
            Message::Values(round) => {
                let current = self.catalog.as_ref();
                match current.filter(|catalog| catalog.generation == round.generation) {
                    Some(catalog) => {
                        store.publish(BlockKey::Libre, catalog.readings(round.v));
                        Outcome::Progress
                    }
                    None => Outcome::Ignored,
                }
            }
            Message::Error(failure) => {
                let text = format!("{}: {}", failure.place, failure.msg);
                Outcome::Reported(text.chars().take(ERROR_WIDTH).collect())
            }
        }
    }
}
