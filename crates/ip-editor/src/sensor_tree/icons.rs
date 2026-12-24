//! The image of each node (`TreeItem.cs`), by file name.

/// The image of a node without one of its own.
pub(super) const NONE: &str = "empty.png";

/// An image and the words that call for it: every word of one of the lists must be in
/// the name.
type ByWords = (&'static str, &'static [&'static [&'static str]]);

/// The words that betray the hardware in the name of an HWiNFO group, tried in order.
const BY_NAME: &[ByWords] = &[
    ("cpu.png", &[&["CPU"]]),
    ("nvidia.png", &[&["NVIDIA"], &["GEFORCE"]]),
    ("amd.png", &[&["RADEON"], &["AMD", "GPU"]]),
    ("intel.png", &[&["INTEL", "ARC"], &["INTEL", "GPU"]]),
    ("hdd.png", &[&["DRIVE"], &["SSD"], &["NVME"], &["HDD"]]),
    ("mainboard.png", &[&["MOTHERBOARD"], &["MAINBOARD"]]),
    ("ram.png", &[&["MEMORY"], &["RAM"]]),
    (
        "nic.png",
        &[&["NETWORK"], &["NIC"], &["ETHERNET"], &["WI-FI"]],
    ),
    ("fan.png", &[&["FAN"], &["COOLER"], &["AIO"]]),
    ("battery.png", &[&["BATTERY"]]),
    ("power-supply.png", &[&["PSU"], &["POWER SUPPLY"]]),
];

pub(super) fn hwinfo_hardware(name: &str) -> &'static str {
    let name = name.to_ascii_uppercase();
    let has = |words: &&[&str]| words.iter().all(|word| name.contains(word));
    let found = BY_NAME.iter().find(|(_, any)| any.iter().any(has));
    found.map_or("chip.png", |(icon, _)| icon)
}

pub(super) fn hwinfo_section(kind: &str) -> &'static str {
    match kind {
        "Temperature" => "temperature.png",
        "Voltage" => "voltage.png",
        "Fan" => "fan.png",
        "Current" => "current.png",
        "Power" => "power.png",
        "Frequency" => "clock.png",
        "Usage" => "load.png",
        _ => NONE,
    }
}

/// By the name of the `HardwareType` of the library.
pub(super) fn libre_hardware(kind: &str) -> &'static str {
    match kind {
        "Cpu" => "cpu.png",
        "GpuNvidia" => "nvidia.png",
        "GpuAmd" => "amd.png",
        "GpuIntel" => "intel.png",
        "Storage" => "hdd.png",
        "Motherboard" => "mainboard.png",
        "SuperIO" | "EmbeddedController" => "chip.png",
        "Memory" => "ram.png",
        "Network" => "nic.png",
        "Cooler" => "fan.png",
        "Psu" => "power-supply.png",
        "Battery" => "battery.png",
        _ => NONE,
    }
}

/// The name of the `SensorType`, in lower case.
pub(super) fn libre_section(kind: &str) -> String {
    format!("{}.png", kind.to_ascii_lowercase())
}
