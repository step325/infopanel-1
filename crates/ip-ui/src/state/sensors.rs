//! What the sensor sources publish, as the trees of the Design page need it.

use std::sync::Arc;

use ip_editor::{HwInfoRow, PluginRow};
use ip_sensors::Snapshot;
use ip_sensors::hwinfo::Connection;
use ip_sensors::libre::Catalog;

/// The lists and the latest values of the three sources, filled by the program.
#[derive(Debug, Clone, Default)]
pub struct Sensors {
    /// The HWiNFO connections being read.
    pub connections: Vec<Connection>,
    /// The readings of HWiNFO with the names of their groups (`ip_editor::hwinfo_rows`
    /// for each connection).
    pub hwinfo: Vec<HwInfoRow>,
    /// What the LibreHardwareMonitor helper found.
    pub libre: Catalog,
    /// Why LibreHardwareMonitor gives nothing now, while it is on.
    pub libre_note: Option<String>,
    /// The entries of the loaded plugins.
    pub plugins: Vec<PluginRow>,
    /// The latest values; HWiNFO counts as reachable while it publishes here.
    pub readings: Arc<Snapshot>,
}
