//! The eight lists of the settings, each read with what its family saves.

use ip_model::{Listed, PanelDevice, PanelModel};
use ip_ui::PanelFamily;

use super::{Entry, Read, Spec, Stream};
use crate::panels::spec;

fn known<M: PanelModel>(list: &[Listed<PanelDevice<M>>]) -> impl Iterator<Item = &PanelDevice<M>> {
    list.iter().filter_map(Listed::known)
}

fn first_families(read: &Read<'_>, found: &mut Vec<Entry>) {
    let (devices, on) = (&read.settings.devices, &read.settings.multi_device);
    for device in known(&devices.beada) {
        let id = device.base.device_id.clone();
        let spec = Spec::Beada { id };
        let family = PanelFamily::Beada;
        found.push(read.entry(family, &device.base, Stream::Global, spec, on.beada));
    }
    for device in known(&devices.turing) {
        let base = &device.base;
        let spec = spec::turing(&device.model, &base.device_id, &base.device_location);
        // A serial panel has no rate of its own (`TuringPanelSerialTask.cs:175`).
        let stream = match spec {
            Spec::TuringUsb { .. } => Stream::Own(&device.options),
            _ => Stream::Global,
        };
        found.push(read.entry(PanelFamily::Turing, base, stream, spec, on.turing));
    }
    for device in known(&devices.lian_li) {
        let base = &device.base;
        let spec = spec::lian_li(&device.model, &base.device_id);
        let stream = Stream::Own(&device.options);
        found.push(read.entry(PanelFamily::LianLi, base, stream, spec, on.lian_li));
    }
}

fn thermal_families(read: &Read<'_>, found: &mut Vec<Entry>) {
    let (devices, on) = (&read.settings.devices, &read.settings.multi_device);
    for device in known(&devices.thermalright) {
        let base = &device.base;
        let spec = spec::thermalright(&device.model, &base.device_id, &base.device_location);
        let stream = Stream::Own(&device.options.stream);
        let family = PanelFamily::Thermalright;
        let mut entry = read.entry(family, base, stream, spec, on.thermalright);
        entry.live.mask = device.options.display_mask.clone();
        entry.live.flicker_fix = device.options.flicker_fix;
        found.push(entry);
    }
    for device in known(&devices.thermaltake) {
        let base = &device.base;
        let spec = spec::thermaltake(&device.model, &base.device_id);
        let stream = Stream::Own(&device.options);
        let family = PanelFamily::Thermaltake;
        found.push(read.entry(family, base, stream, spec, on.thermaltake));
    }
}

fn last_families(read: &Read<'_>, found: &mut Vec<Entry>) {
    let (devices, on) = (&read.settings.devices, &read.settings.multi_device);
    for device in known(&devices.jl) {
        let base = &device.base;
        let spec = spec::jl(&device.model, &base.device_id, &base.device_location);
        let stream = Stream::Own(&device.options);
        found.push(read.entry(PanelFamily::Jl, base, stream, spec, on.jl));
    }
    for device in known(&devices.jonsbo) {
        let base = &device.base;
        let spec = spec::jonsbo(&device.model, &base.device_id, &base.device_location);
        let stream = Stream::Own(&device.options);
        found.push(read.entry(PanelFamily::Jonsbo, base, stream, spec, on.jonsbo));
    }
    for device in known(&devices.vmax) {
        let base = &device.base;
        let spec = Spec::Bridge {
            kind: ip_panels::ms9132::Ms9132Kind::Vmax46,
            id: base.device_id.clone(),
        };
        let stream = Stream::Own(&device.options.stream);
        let mut entry = read.entry(PanelFamily::Vmax, base, stream, spec, on.vmax);
        entry.live.screen_on = device.options.screen_switch;
        // `VmaxPanelDevice.cs:44`.
        entry.live.settings.brightness = entry.live.settings.brightness.min(99);
        found.push(entry);
    }
}

pub(super) fn read(read: &Read<'_>, found: &mut Vec<Entry>) {
    first_families(read, found);
    thermal_families(read, found);
    last_families(read, found);
}
