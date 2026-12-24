//! Settings of sensors, panels and web server.

use crate::item::slot::Slot;

/// LibreHardwareMonitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorSettings {
    /// Starts it.
    pub libre_hardware_monitor: bool,
    /// Reads the drives too.
    pub libre_hardware_monitor_storage: bool,
    /// Seconds between two readings of the drives.
    pub libre_hardware_monitor_storage_interval: i32,
    /// `host:port` of a LibreHardwareMonitor already open, read through its web server in
    /// place of the helper of this program. Not of the C# program: written only when set.
    pub libre_hardware_monitor_external: Option<String>,
}

impl Default for SensorSettings {
    fn default() -> Self {
        Self {
            libre_hardware_monitor: true,
            libre_hardware_monitor_storage: true,
            libre_hardware_monitor_storage_interval: 30,
            libre_hardware_monitor_external: None,
        }
    }
}

impl SensorSettings {
    pub(super) const NAMES: &'static [&'static str] = &[
        "LibreHardwareMonitor",
        "LibreHardwareMonitorStorage",
        "LibreHardwareMonitorStorageInterval",
        "LibreHardwareMonitorExternal",
    ];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "LibreHardwareMonitor" => Slot::Bool(&mut self.libre_hardware_monitor),
            "LibreHardwareMonitorStorage" => Slot::Bool(&mut self.libre_hardware_monitor_storage),
            "LibreHardwareMonitorStorageInterval" => {
                Slot::Int(&mut self.libre_hardware_monitor_storage_interval)
            }
            "LibreHardwareMonitorExternal" => {
                Slot::OptionalText(&mut self.libre_hardware_monitor_external)
            }
            _ => return None,
        })
    }
}

/// The multi device switch of each family of panels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MultiDeviceModes {
    /// BeadaPanel.
    pub beada: bool,
    /// Turing.
    pub turing: bool,
    /// Lian Li.
    pub lian_li: bool,
    /// Thermalright.
    pub thermalright: bool,
    /// Thermaltake.
    pub thermaltake: bool,
    /// JL.
    pub jl: bool,
    /// Jonsbo.
    pub jonsbo: bool,
    /// VMAX.
    pub vmax: bool,
}

impl MultiDeviceModes {
    pub(super) const NAMES: &'static [&'static str] = &[
        "BeadaPanelMultiDeviceMode",
        "TuringPanelMultiDeviceMode",
        "LianLiPanelMultiDeviceMode",
        "ThermalrightPanelMultiDeviceMode",
        "ThermaltakePanelMultiDeviceMode",
        "JlPanelMultiDeviceMode",
        "JonsboPanelMultiDeviceMode",
        "VmaxPanelMultiDeviceMode",
    ];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(Slot::Bool(match name {
            "BeadaPanelMultiDeviceMode" => &mut self.beada,
            "TuringPanelMultiDeviceMode" => &mut self.turing,
            "LianLiPanelMultiDeviceMode" => &mut self.lian_li,
            "ThermalrightPanelMultiDeviceMode" => &mut self.thermalright,
            "ThermaltakePanelMultiDeviceMode" => &mut self.thermaltake,
            "JlPanelMultiDeviceMode" => &mut self.jl,
            "JonsboPanelMultiDeviceMode" => &mut self.jonsbo,
            "VmaxPanelMultiDeviceMode" => &mut self.vmax,
            _ => return None,
        }))
    }
}

/// The web server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebServerSettings {
    /// Runs it (`WebServer`).
    pub enabled: bool,
    /// Address it listens on.
    pub listen_ip: String,
    /// Port.
    pub listen_port: i32,
    /// Milliseconds between two updates of a page.
    pub refresh_rate: i32,
}

impl Default for WebServerSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            listen_ip: "127.0.0.1".to_owned(),
            listen_port: 80,
            refresh_rate: 66,
        }
    }
}

impl WebServerSettings {
    pub(super) const NAMES: &'static [&'static str] = &[
        "WebServer",
        "WebServerListenIp",
        "WebServerListenPort",
        "WebServerRefreshRate",
    ];

    pub(super) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "WebServer" => Slot::Bool(&mut self.enabled),
            "WebServerListenIp" => Slot::Text(&mut self.listen_ip),
            "WebServerListenPort" => Slot::Int(&mut self.listen_port),
            "WebServerRefreshRate" => Slot::Int(&mut self.refresh_rate),
            _ => return None,
        })
    }
}
