//! What the search of each family takes from the devices it lists. The wrong drivers
//! of Thermalright are in the parent file.

use ip_transport::{FakeDevice, ReportLengths, TransportError, TransportKind};
use ip_ui::{FoundPanel, PanelFamily};

use super::devices::{Bench, bridge, bulk, device, port, search_of};

/// Identifier, location, model, frame rate and serial number.
type Row<'a> = (&'a str, &'a str, &'a str, Option<i32>, &'a str);

fn rows(panels: &[FoundPanel]) -> Vec<Row<'_>> {
    let rows = panels.iter().map(|panel| {
        (
            panel.device_id.as_str(),
            panel.location.as_str(),
            panel.model.as_str(),
            panel.frame_rate,
            panel.serial.as_str(),
        )
    });
    rows.collect()
}

fn found(bench: Bench, family: PanelFamily) -> Vec<FoundPanel> {
    search_of(bench).run(family).unwrap().panels
}

/// A `BeadaPanel` of model 6 that answers `GetPanelInfo` with the serial `ABC123`.
fn beada_panel() -> FakeDevice {
    let mut reply = vec![0; 100];
    reply[..11].copy_from_slice(b"STATUS-LINK");
    reply[11..13].copy_from_slice(&[1, 1]);
    reply[20..26].copy_from_slice(&[2, 3, 2, 1, 1, 2]);
    reply[26..32].copy_from_slice(b"ABC123");
    let panel = FakeDevice::new();
    // Nothing is queued on the two endpoints that are drained first.
    for _ in 0..2 {
        panel.push_read_error(TransportError::Timeout { transferred: 0 });
    }
    panel.push_read(&reply);
    panel
}

/// 05-04, 05-05: a `BeadaPanel` is what answers, with its serial number; one that has no
/// location is left out.
#[test]
fn a_beada_panel_is_found_with_what_it_says() {
    let bench = Bench::default();
    let mut nowhere = bulk((0x4e58, 0x1001), "nowhere", "");
    nowhere.location = None;
    let here = bulk((0x4e58, 0x1001), "beada", "Port_2");
    bench.devices.set_devices(vec![here, nowhere]);
    bench.opener.set_device("beada", beada_panel());
    bench.opener.set_device("nowhere", beada_panel());
    let panels = found(bench, PanelFamily::Beada);
    let wanted = [("beada", "Port_2", "Model6", None, "ABC123")];
    assert_eq!(rows(&panels), wanted);
}

#[test]
fn the_turing_panels_of_usb_and_of_the_serial_ports_are_found() {
    let bench = Bench::default();
    let mut nowhere = bulk((0x1cbe, 0x0088), "nowhere", "");
    nowhere.location = None;
    bench.devices.set_devices(vec![
        bulk((0x1cbe, 0x0088), "usb", "Port_1"),
        nowhere,
        port((0x1d6b, 0x0106), "serial", "COM4"),
    ]);
    let panels = found(bench, PanelFamily::Turing);
    let wanted = [
        ("usb", "Port_1", "REV_88INCH_USB", None, ""),
        ("serial", "COM4", "REV_5INCH", None, ""),
    ];
    assert_eq!(rows(&panels), wanted);
}

#[test]
fn a_lian_li_screen_is_found_where_it_is_plugged_in() {
    let bench = Bench::default();
    let mut nowhere = bulk((0x1cbe, 0xa088), "nowhere", "");
    nowhere.location = None;
    let here = bulk((0x1cbe, 0xa088), "lian", "Port_3");
    bench.devices.set_devices(vec![here, nowhere]);
    let panels = found(bench, PanelFamily::LianLi);
    let wanted = [("lian", "Port_3", "UniversalScreen88Inch", None, "")];
    assert_eq!(rows(&panels), wanted);
}

#[test]
fn a_thermaltake_panel_is_named_by_the_parts_of_its_path() {
    let bench = Bench::default();
    let path = r"\\?\hid#vid_264a&pid_2347#7&1a2b&0&0000#{guid}";
    let mut hid = device(TransportKind::Hid, (0x264a, 0x2347), path, path);
    hid.report_lengths = Some(ReportLengths {
        input: 1024,
        output: 1024,
        feature: 0,
    });
    bench.devices.set_devices(vec![hid]);
    let panels = found(bench, PanelFamily::Thermaltake);
    let id = r"vid_264a&pid_2347\7&1a2b&0&0000";
    let wanted = [(id, "7&1a2b&0&0000", "ToughLiquid6Inch", None, "")];
    assert_eq!(rows(&panels), wanted);
}

/// The products of the other brands are searched too; the DS916 is not a JL.
#[test]
fn a_jl_panel_is_a_chill_arc_at_30_frames() {
    let bench = Bench::default();
    bench.devices.set_devices(vec![
        port((0x33c3, 0x7788), "jl", "COM6"),
        port((0x33c3, 0x7791), "other-brand", "COM7"),
        port((0x33c3, 0xf101), "ds916", "COM5"),
    ]);
    let panels = found(bench, PanelFamily::Jl);
    let wanted = [
        ("jl", "COM6", "ChillArc360", Some(30), ""),
        ("other-brand", "COM7", "ChillArc360", Some(30), ""),
    ];
    assert_eq!(rows(&panels), wanted);
}

const BRIDGE: &str = r"USB\VID_345F&PID_9132\SER1";

/// `JonsboPanelModelDatabase`: 25 frames for the DS916, 15 for the DS339, which is
/// named by the serial number of its bridge.
#[test]
fn the_jonsbo_panels_are_found_with_their_frame_rates() {
    let bench = Bench::default();
    let [hid, video] = bridge();
    let ds916 = port((0x33c3, 0xf101), "ds916", "COM5");
    bench.devices.set_devices(vec![ds916, hid, video]);
    // A HID interface that gives no EDID: the DS339.
    bench.opener.set_device("hid-1", FakeDevice::new());
    let panels = found(bench, PanelFamily::Jonsbo);
    let wanted = [
        ("ds916", "COM5", "DS916", Some(25), ""),
        (BRIDGE, "SER1", "DS339", Some(15), ""),
    ];
    assert_eq!(rows(&panels), wanted);
    assert!(panels[1].names.iter().any(|name| name == BRIDGE));
}

/// The reads of an EDID whose preferred timing is 320x960.
fn vmax_bridge() -> FakeDevice {
    let mut edid = [0; 128];
    edid[..8].copy_from_slice(&[0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
    edid[0x38..0x3b].copy_from_slice(&[0x40, 0, 0x10]);
    edid[0x3b..0x3e].copy_from_slice(&[0xc0, 0, 0x30]);
    let panel = FakeDevice::new();
    for offset in [0x00, 0x04, 0x34, 0x38, 0x3c] {
        let mut reply = [0; 8];
        reply[..3].copy_from_slice(&[0xb5, 0xc0, offset]);
        let at = usize::from(offset);
        reply[3..7].copy_from_slice(&edid[at..at + 4]);
        panel.push_read(&reply);
    }
    panel
}

#[test]
fn a_bridge_whose_panel_is_320x960_is_a_vmax() {
    let connected = || {
        let bench = Bench::default();
        let mut interfaces = bridge();
        for interface in &mut interfaces {
            interface.location = Some("Port_4".to_owned());
        }
        bench.devices.set_devices(interfaces.to_vec());
        bench.opener.set_device("hid-1", vmax_bridge());
        bench
    };
    let panels = found(connected(), PanelFamily::Vmax);
    let wanted = [(BRIDGE, "Port_4", "Vmax46Inch", None, "")];
    assert_eq!(rows(&panels), wanted);
    assert!(panels[0].names.iter().any(|name| name == BRIDGE));
    assert!(
        found(connected(), PanelFamily::Jonsbo).is_empty(),
        "not a DS339"
    );
}
