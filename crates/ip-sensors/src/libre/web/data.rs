//! The `Data` sensors, whose unit changed after 0.9.7-pre742.
//!
//! Commit 677a3a56 of LibreHardwareMonitor counts them in bytes and folds `SmallData` (the
//! memory of the GPUs, in MB of 2^20 bytes) into them, keeping the indexes. The declared
//! version does not tell the two apart: both say 0.9.7. The profiles come from the build
//! before, so its types, identifiers and units are given back. That build has two kinds of
//! GB: 2^30 bytes, but 10^9 for the free and total space of a disk.

use super::number::{formatted, number};
use super::tree::Node;
use crate::libre::{LibreHardware, LibreSensor};

const MEGA: f32 = 1_048_576.0;
const GIGA: f32 = 1_073_741_824.0;
const DECIMAL_GIGA: f32 = 1_000_000_000.0;
/// `Free Space` and `Total Space` of a disk, in `StorageDevice.cs`.
const DISK_SPACE: [i32; 2] = [31, 32];
/// `Data Read` and `Data Written` of a disk: whole GiB in that build.
const DISK_COUNTERS: [i32; 2] = [21, 22];

/// Whether this `Data` sensor, on this type of hardware, can only come from a build that
/// counts bytes: a GPU had none before, and the texts no longer match the numbers.
pub(super) fn counts_bytes(node: &Node, hardware: &str) -> bool {
    is_gpu(hardware)
        || [(&node.value, &node.shown), (&node.max, &node.shown_max)]
            .iter()
            .any(|(raw, shown)| match shown.split(' ').nth(1) {
                // The build of the profiles only ever shows GB.
                Some("KB" | "MB" | "TB") => true,
                Some("GB") => {
                    let raw = raw.as_deref().and_then(number);
                    let both = raw.zip(formatted(shown));
                    // The text is rounded to one decimal; bytes are a billion times more.
                    both.is_some_and(|(raw, shown)| (raw - shown).abs() > 1.0)
                }
                _ => false,
            })
}

/// Turns the `Data` sensors of a build that counts bytes into those of the profiles.
pub(super) fn restore(sensors: &mut [(LibreSensor, [Option<f32>; 3])], hardware: &[LibreHardware]) {
    let data = sensors.iter_mut().filter(|(s, _)| &*s.kind == "Data");
    for (sensor, numbers) in data {
        let owner = hardware.get(sensor.hardware);
        let gpu = owner.is_some_and(|h| is_gpu(&h.kind));
        if gpu {
            sensor.kind = "SmallData".into();
            if let Some((start, index)) = sensor.id.rsplit_once("/data/") {
                sensor.id = format!("{start}/smalldata/{index}").into();
            }
        }
        let disk = owner.is_some_and(|h| &*h.kind == "Storage");
        let unit = match (gpu, disk && DISK_SPACE.contains(&sensor.index)) {
            (true, _) => MEGA,
            (false, true) => DECIMAL_GIGA,
            (false, false) => GIGA,
        };
        let whole = disk && DISK_COUNTERS.contains(&sensor.index);
        *numbers = numbers.map(|n| {
            let n = n.map(|n| n / unit);
            if whole { n.map(f32::trunc) } else { n }
        });
    }
}

fn is_gpu(hardware: &str) -> bool {
    hardware.starts_with("Gpu")
}
