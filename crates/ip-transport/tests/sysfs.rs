//! The list of Linux over a sysfs made by the test. Paths and file names are
//! those of the kernel; the identifiers take the form Windows gives, so that
//! the names the drivers build are those of the C#.

#![cfg(unix)]

mod fake_sysfs;

use fake_sysfs::Root;
use ip_transport::system::Sysfs;
use ip_transport::{DeviceInfo, ReportLengths, TransportKind, UsbId};

fn list(root: &Root, kind: TransportKind) -> Vec<DeviceInfo> {
    Sysfs::new(root.path()).devices(kind)
}

#[test]
fn the_interfaces_of_one_device_share_its_place_and_its_identifier() {
    let root = Root::new("share");
    let usb = root.usb("1-2.3", "345f", "9132", Some("SN1"));
    let hid = usb.interface(0, Some("usbhid"));
    usb.interface(3, None);
    root.hidraw("hidraw0", &hid);
    root.hidraw("hidraw1", &usb.interface(1, Some("usbhid")));
    let hids = list(&root, TransportKind::Hid);
    let bulks = list(&root, TransportKind::Bulk);
    assert_eq!((hids.len(), bulks.len()), (2, 1));
    let parent = r"USB\VID_345F&PID_9132\SN1";
    for found in hids.iter().chain(&bulks) {
        assert_eq!(found.location.as_deref(), Some("1-2.3"));
        assert_eq!(found.parent_id.as_deref(), Some(parent));
        assert_eq!(found.serial_number.as_deref(), Some("SN1"));
        assert_eq!(found.usb_id, Some(UsbId::new(0x345f, 0x9132)));
    }
    assert_eq!(bulks[0].instance_id, parent);
    assert_eq!(hids[0].instance_id, r"HID\VID_345F&PID_9132&MI_00\SN1");
    assert_eq!(hids[1].instance_id, r"HID\VID_345F&PID_9132&MI_01\SN1");
    assert_eq!(hids[0].path, "/dev/hidraw0");
}

#[test]
fn two_devices_alike_without_serial_number_are_told_apart_by_place() {
    let root = Root::new("twins");
    for name in ["1-1", "1-4"] {
        root.usb(name, "4e58", "1001", None).interface(0, None);
    }
    let found = list(&root, TransportKind::Bulk);
    let ids: Vec<&str> = found.iter().map(|d| d.instance_id.as_str()).collect();
    assert_eq!(
        ids,
        [r"USB\VID_4E58&PID_1001\1-1", r"USB\VID_4E58&PID_1001\1-4"]
    );
    assert_eq!(found[1].location.as_deref(), Some("1-4"));
}

#[test]
fn bulk_leaves_out_what_the_kernel_drivers_hold() {
    let root = Root::new("held");
    root.usb("1-1", "0416", "5302", None)
        .interface(0, Some("usbhid"));
    root.usb("1-2", "87ad", "70db", None)
        .interface(0, Some("usbfs"));
    root.usb("usb1", "1d6b", "0002", None)
        .interface(0, Some("hub"));
    let found = list(&root, TransportKind::Bulk);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].usb_id, Some(UsbId::new(0x87ad, 0x70db)));
    assert_eq!(found[0].driver.as_deref(), Some("usbfs"));
}

#[test]
fn a_hid_interface_says_its_report_lengths() {
    let root = Root::new("lengths");
    let usb = root.usb("2-1", "264a", "2347", None);
    let hidraw = root.hidraw("hidraw3", &usb.interface(0, Some("usbhid")));
    // 1024 bytes in and out, 8 of feature, unnumbered.
    let descriptor = [
        0x06, 0x00, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x75, 0x08, 0x96, 0x00, 0x04, 0x09, 0x02, 0x81,
        0x02, 0x09, 0x03, 0x91, 0x02, 0x95, 0x08, 0x09, 0x04, 0xb1, 0x02, 0xc0,
    ];
    hidraw.descriptor(&descriptor);
    let found = list(&root, TransportKind::Hid);
    let lengths = ReportLengths {
        input: 1024,
        output: 1024,
        feature: 8,
    };
    assert_eq!(found[0].report_lengths, Some(lengths));
}

#[test]
fn serial_ports_of_usb_devices_are_listed() {
    let root = Root::new("tty");
    let acm = root.usb("1-5", "1a86", "5722", Some("20080411"));
    root.tty("ttyACM0", &acm.interface(0, Some("cdc_acm")));
    let bridge = root.usb("1-6", "1a86", "7523", None);
    root.tty_of_converter("ttyUSB0", &bridge.interface(0, Some("ch341")));
    root.tty_without_device("tty0");
    let found = list(&root, TransportKind::Serial);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].instance_id, r"USB\VID_1A86&PID_5722\20080411");
    assert_eq!(found[0].path, "/dev/ttyACM0");
    assert_eq!(found[1].instance_id, r"USB\VID_1A86&PID_7523\1-6");
    assert_eq!(found[1].location.as_deref(), Some("1-6"));
}

// `DeviceId` = `SCSI\{vendor}_{product}` (`ThermalrightPanelHelper.cs:173`).
#[test]
fn a_disk_is_listed_with_the_strings_the_saved_name_is_made_of() {
    let root = Root::new("scsi");
    let usb = root.usb("3-2", "0402", "3922", Some("X"));
    root.scsi(
        "sg1",
        &usb.interface(0, Some("usb-storage")),
        "USBLCD  ",
        "LCD Panel       ",
    );
    let found = list(&root, TransportKind::Scsi);
    let disk = &found[0];
    assert_eq!(disk.instance_id, r"SCSI\USBLCD_LCD Panel");
    assert_eq!(disk.manufacturer.as_deref(), Some("USBLCD"));
    assert_eq!(disk.product.as_deref(), Some("LCD Panel"));
    assert_eq!((disk.path.as_str(), disk.usb_id), ("/dev/sg1", None));
    assert_eq!(disk.location.as_deref(), Some("3-2"));
    assert_eq!(disk.parent_id.as_deref(), Some(r"USB\VID_0402&PID_3922\X"));
    assert_eq!(disk.driver.as_deref(), Some("usb-storage"));
}

#[test]
fn a_system_without_these_directories_lists_nothing() {
    let root = Root::new("empty");
    for kind in [
        TransportKind::Bulk,
        TransportKind::Hid,
        TransportKind::Serial,
    ] {
        assert!(list(&root, kind).is_empty());
    }
}
