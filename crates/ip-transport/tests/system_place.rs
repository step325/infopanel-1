//! Where a listed interface sits and which device it belongs to, over a fake
//! list of the nodes of Windows. The layout of the nodes is deduced from the
//! documentation of Windows and from what the C# reads of them
//! (`VmaxPanelHelper.cs:96-140`), not observed on a PC.

mod fake_tree;

use fake_tree::{Tree, two_bridges};
use ip_transport::system::{entry, raw_usb_driver, serial_of, usb_id_of};
use ip_transport::{TransportKind, UsbId};

const DEVICE: &str = r"USB\VID_345F&PID_9132\6&1A2B&0&2";
const PLACE: &str = "Port_#0002.Hub_#0004";
const VIDEO: &str = r"USB\VID_345F&PID_9132&MI_03\7&AB&0&0003";
const COLLECTIONS: [&str; 2] = [
    r"HID\VID_345F&PID_9132&MI_00&COL01\8&CD&0&0000",
    r"HID\VID_345F&PID_9132&MI_00&COL02\8&CD&0&0001",
];

#[test]
fn every_interface_of_a_device_says_the_place_of_the_device() {
    let tree = two_bridges();
    let mut entries: Vec<_> = COLLECTIONS
        .iter()
        .map(|id| entry(&tree, TransportKind::Hid, id, "path"))
        .collect();
    entries.push(entry(&tree, TransportKind::Bulk, DEVICE, "path"));
    entries.push(entry(&tree, TransportKind::Bulk, VIDEO, "path"));
    for found in &entries {
        assert_eq!(found.location.as_deref(), Some(PLACE), "{found:?}");
        assert_eq!(found.parent_id.as_deref(), Some(DEVICE), "{found:?}");
    }
}

#[test]
fn the_identifier_of_the_parent_is_beside_that_of_the_interface() {
    let found = entry(&two_bridges(), TransportKind::Hid, COLLECTIONS[1], "p");
    assert_eq!(found.instance_id, COLLECTIONS[1]);
    assert_eq!(found.parent_id.as_deref(), Some(DEVICE));
    assert_eq!(found.usb_id, Some(UsbId::new(0x345f, 0x9132)));
    assert_eq!(found.path, "p");
}

#[test]
fn two_bridges_alike_are_at_two_places() {
    let tree = two_bridges();
    let second = r"HID\VID_345F&PID_9132&MI_00&COL01\8&EF&0&0000";
    let found = entry(&tree, TransportKind::Hid, second, "p");
    assert_eq!(found.location.as_deref(), Some("Port_#0003.Hub_#0004"));
    assert_ne!(found.parent_id.as_deref(), Some(DEVICE));
}

#[test]
fn a_device_without_location_information_has_its_location_path() {
    let mut tree = Tree::default();
    tree.add(DEVICE, None).location_path = Some("PCIROOT(0)#USB(2)".into());
    let found = entry(&tree, TransportKind::Bulk, DEVICE, "p");
    assert_eq!(found.location.as_deref(), Some("PCIROOT(0)#USB(2)"));
}

#[test]
fn what_is_on_no_usb_device_has_no_parent_and_its_own_place() {
    let port = r"ACPI\PNP0501\1";
    let mut tree = Tree::default();
    tree.add(port, None).location = Some("Motherboard".into());
    let found = entry(&tree, TransportKind::Serial, port, "COM1");
    assert_eq!((found.parent_id, found.usb_id), (None, None));
    assert_eq!(found.location.as_deref(), Some("Motherboard"));
}

#[test]
fn a_device_that_is_not_in_the_list_keeps_its_identifier_only() {
    let found = entry(&Tree::default(), TransportKind::Hid, COLLECTIONS[0], "p");
    assert_eq!((found.parent_id, found.location), (None, None));
    assert_eq!(found.usb_id, Some(UsbId::new(0x345f, 0x9132)));
}

// A panel of one interface: the C# saves `DeviceID` and `LocationInformation`
// of the device (`UsbPanelsPage.xaml.cs:70-71`).
#[test]
fn a_device_of_one_interface_is_its_own_parent() {
    let beada = r"USB\VID_4E58&PID_1001\A1B2C3";
    let mut tree = Tree::default();
    let node = tree.add(beada, None);
    node.location = Some(PLACE.into());
    node.service = Some("WinUSB".into());
    let found = entry(&tree, TransportKind::Bulk, beada, beada);
    assert_eq!(found.instance_id, beada);
    assert_eq!(found.parent_id.as_deref(), Some(beada));
    assert_eq!(found.driver.as_deref(), Some("WinUSB"));
}

// SCSI disks have no VID and PID in the list (`ThermalrightPanelHelper.cs:181`)
// but sit on a USB device all the same.
#[test]
fn a_disk_has_the_place_of_its_device_and_no_usb_identifiers() {
    let device = r"USB\VID_0402&PID_3922\123";
    let disk = r"USBSTOR\DISK&VEN_USBLCD&PROD_PANEL\123&0";
    let mut tree = Tree::default();
    tree.add(device, None).location = Some(PLACE.into());
    tree.add(disk, Some(device));
    let found = entry(&tree, TransportKind::Scsi, disk, r"\\.\PhysicalDrive1");
    assert_eq!(found.usb_id, None);
    assert_eq!(found.parent_id.as_deref(), Some(device));
    assert_eq!(found.location.as_deref(), Some(PLACE));
}

#[test]
fn bulk_lists_what_a_raw_usb_driver_reaches() {
    let mut tree = two_bridges();
    // The composite driver holds the device, WinUSB its video interface.
    assert_eq!(raw_usb_driver(&tree, DEVICE).as_deref(), Some("WinUSB"));
    let cases = [("WinUSB", true), ("libusbK", true), ("libusb0", true)];
    let others = [("HidUsb", false), ("USBSTOR", false), ("usbccgp", false)];
    for (service, raw) in cases.into_iter().chain(others) {
        let id = r"USB\VID_0416&PID_5406\1";
        tree.add(id, None).service = Some(service.into());
        assert_eq!(raw_usb_driver(&tree, id).is_some(), raw, "{service}");
    }
}

#[test]
fn usb_identifiers_are_read_from_an_instance_identifier() {
    let ids = UsbId::new(0x1a86, 0x5722);
    assert_eq!(usb_id_of(r"USB\VID_1A86&PID_5722\5&1"), Some(ids));
    assert_eq!(usb_id_of(r"usb\vid_1a86&pid_5722&mi_00\5"), Some(ids));
    assert_eq!(usb_id_of(r"ACPI\PNP0501\1"), None);
    assert_eq!(usb_id_of(r"USB\VID_1A8&PID_5722\1"), None);
}

// Windows ends the identifier with the serial number of a device that has one,
// and with numbers of its own, joined by `&`, for one that has none.
#[test]
fn the_serial_number_is_the_end_of_the_identifier_unless_windows_made_it() {
    assert_eq!(
        serial_of(r"USB\VID_1A86&PID_5722\20080411").as_deref(),
        Some("20080411")
    );
    assert_eq!(serial_of(DEVICE), None);
    assert_eq!(serial_of(r"USB\VID_1A86&PID_5722\"), None);
    assert_eq!(serial_of("COM3"), None);
}
