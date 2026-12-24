//! The connections, the names they are shown with (`GetAvailableConnections`) and the
//! status the reader shares.

use std::sync::{Arc, PoisonError, RwLock};

use super::{Layout, ReadError, SensorBlock};
use crate::HwInfoKey;

/// What the reader can tell the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HwInfoStatus {
    /// Connections being read, the local one first.
    pub connections: Vec<Connection>,
    /// The sensor groups of those connections, each in the order of HWiNFO: the readings
    /// carry their ids alone.
    pub groups: Vec<GroupName>,
    /// Why the local memory could not be read at the last attempt; `None` if it was.
    pub local_error: Option<ReadError>,
}

/// Status shared between the reader thread and its owner.
pub(crate) type SharedStatus = Arc<RwLock<HwInfoStatus>>;

pub(crate) fn read_status(status: &SharedStatus) -> HwInfoStatus {
    status
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The name of one sensor group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupName {
    /// The connection it is of.
    pub remote: i32,
    /// Identifier of the group.
    pub id: u32,
    /// Instance of the group.
    pub instance: u32,
    /// Original name.
    pub name: Arc<str>,
}

/// One HWiNFO memory being read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    /// [`HwInfoKey::LOCAL`], or 1, 2, ... for remote PCs.
    pub remote: i32,
    /// `Local`, `Remote 2` or `Remote 2: name`.
    pub name: String,
}

impl GroupName {
    pub(crate) fn of(remote: i32, layout: &Layout) -> Vec<Self> {
        let name = |group: &SensorBlock| Self {
            remote,
            id: group.id,
            instance: group.instance,
            name: Arc::clone(&group.name_default),
        };
        layout.sensors.iter().map(name).collect()
    }
}

impl Connection {
    /// Names a connection from the original name of its first sensor group. A leading
    /// `[Desktop-ID]` replaces the whole name.
    pub(crate) fn new(remote: i32, first_group: Option<&str>) -> Self {
        let name = match first_group {
            _ if remote == HwInfoKey::LOCAL => "Local".to_owned(),
            None => format!("Remote {remote}"),
            Some(group) => format!("Remote {remote}: {}", short_name(group)),
        };
        Self { remote, name }
    }
}

fn short_name(group: &str) -> &str {
    let inside = group
        .strip_prefix('[')
        .and_then(|rest| rest.split_once(']'))
        .map(|(inside, _)| inside);
    // C# asks for the closing bracket past position 1, so "[]" keeps the whole name.
    inside.filter(|text| !text.is_empty()).unwrap_or(group)
}
