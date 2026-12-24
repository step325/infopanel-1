//! The `HardwareType` of a node, which `data.json` only shows through its icon.

/// Name and icon of each type, in the order of the enum: the order the C# lists sort by.
const KINDS: [(&str, &str); 14] = [
    ("Motherboard", "mainboard.png"),
    ("SuperIO", "chip.png"),
    ("Cpu", "cpu.png"),
    ("Memory", "ram.png"),
    ("GpuNvidia", "nvidia.png"),
    ("GpuAmd", "ati.png"),
    ("GpuIntel", "intel.png"),
    ("Storage", "hdd.png"),
    ("Network", "nic.png"),
    ("Cooler", "fan.png"),
    // It has no icon of its own and gets the default one, that of the processors.
    ("EmbeddedController", "cpu.png"),
    ("Psu", "power-supply.png"),
    ("Battery", "battery.png"),
    ("PowerMonitor", "powermonitor.png"),
];

/// The type of the hardware with this `ImageURL` and identifier.
pub(super) fn hardware_kind(image: &str, id: &str) -> &'static str {
    let file = image.rsplit('/').next().unwrap_or_default();
    // Embedded controllers are `/lpc/ec`; no processor is under `/lpc`.
    if file == "cpu.png" && id.starts_with("/lpc/") {
        return "EmbeddedController";
    }
    let found = KINDS.iter().find(|(_, icon)| *icon == file);
    found.map_or("Unknown", |(name, _)| name)
}

/// Position of a type in the enum; unknown ones come last.
pub(super) fn rank(kind: &str) -> usize {
    let found = KINDS.iter().position(|(name, _)| *name == kind);
    found.unwrap_or(KINDS.len())
}
