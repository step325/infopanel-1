//! Which device each saved panel takes, above all with two alike, and what the
//! search lists. The C# opens the first HID interface and the first bulk device
//! it meets (`HidPanelDevice.cs:30-68`, `TDT:1742-1811`): that is corrected.
//! The nearest, `serial_discovery.rs`, does this for serial ports.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_panels::PanelError;
use ip_panels::thermalright::{discover, misdriven, saved_names};
use ip_transport::{ReportLengths, TransportKind, UsbId};
use tr::{
    Bench, DISK_PATH, bulk_at, bulk_info, connect, hid_info, open, opened_paths, saved_at,
    scsi_disk,
};

#[test]
fn two_trofeo_alike_are_told_apart_by_their_saved_path() {
    let bench = Bench::trofeo("TrofeoVision");
    connect(&bench, vec![hid_info("hid-1"), hid_info("hid-2")]);
    let mut second = saved_at(&bench, "hid-2");
    let mut first = saved_at(&bench, "HID-1");
    let _b = open(&bench, &mut second).ok().unwrap();
    let _a = open(&bench, &mut first).ok().unwrap();
    assert_eq!(opened_paths(&bench), ["hid-2", "hid-1"]);
}

#[test]
fn a_panel_moved_to_another_port_is_taken_but_never_the_one_saved_for_another() {
    let bench = Bench::trofeo("TrofeoVision");
    let mut first = saved_at(&bench, "hid-1");
    let mut second = saved_at(&bench, "hid-2");
    // The first is unplugged: the second is not for it.
    connect(&bench, vec![hid_info("hid-2")]);
    assert_eq!(open(&bench, &mut first).err(), Some(PanelError::NotFound));
    // Back on another port.
    connect(&bench, vec![hid_info("hid-2"), hid_info("hid-3")]);
    let _a = open(&bench, &mut first).ok().unwrap();
    let _b = open(&bench, &mut second).ok().unwrap();
    assert_eq!(opened_paths(&bench), ["hid-3", "hid-2"]);
}

#[test]
fn two_unknown_paths_are_not_guessed_and_no_two_drivers_hold_one_panel() {
    let bench = Bench::trofeo("TrofeoVision");
    let mut first = saved_at(&bench, "hid-1");
    connect(&bench, vec![hid_info("hid-8"), hid_info("hid-9")]);
    assert_eq!(open(&bench, &mut first).err(), Some(PanelError::NotFound));
    let mut second = saved_at(&bench, "hid-2");
    connect(&bench, vec![hid_info("hid-9")]);
    let held = open(&bench, &mut first).ok().unwrap();
    assert_eq!(open(&bench, &mut second).err(), Some(PanelError::NotFound));
    // One held by the first is no choice for the second.
    connect(&bench, vec![hid_info("hid-9"), hid_info("hid-7")]);
    assert!(open(&bench, &mut second).is_ok());
    drop(held);
}

#[test]
fn an_interface_with_reports_too_short_is_not_the_panel() {
    let bench = Bench::trofeo("TrofeoVision");
    let mut short = hid_info("hid-1");
    short.report_lengths = Some(ReportLengths {
        input: 64,
        output: 64,
        feature: 0,
    });
    connect(&bench, vec![short]);
    let mut driver = saved_at(&bench, "hid-1");
    assert_eq!(open(&bench, &mut driver).err(), Some(PanelError::NotFound));
}

#[test]
fn two_chizhu_alike_are_told_apart_by_their_identifier() {
    let bench = Bench::chizhu(None);
    let usb = UsbId::new(0x87ad, 0x70db);
    let other = r"USB\VID_87AD&PID_70DB\OTHER";
    let devices = vec![
        bulk_info(other, "usb-2", usb),
        bulk_info(&tr::CHIZHU_PANEL.to_lowercase(), "usb-1", usb),
    ];
    let fakes = connect(&bench, devices);
    fakes[1].fail_write(0, ip_transport::TransportError::Disconnected);
    let _ = bench.open();
    assert_eq!(opened_paths(&bench), ["usb-1"]);
    let gone = Bench::chizhu(None);
    connect(&gone, vec![bulk_info(other, "usb-2", usb)]);
    assert_eq!(gone.open().err(), Some(PanelError::NotFound));
}

#[test]
fn the_search_lists_every_panel_apart() {
    let bench = Bench::trofeo("TrofeoVision");
    let chizhu = UsbId::new(0x87ad, 0x70db);
    let mut short = hid_info("hid-short");
    short.report_lengths = None;
    connect(
        &bench,
        vec![
            hid_info("hid-1"),
            hid_info("hid-2"),
            short,
            bulk_info("a", "usb-1", chizhu),
            bulk_info("b", "usb-2", chizhu),
            bulk_at("usb-9", "port-9"),
        ],
    );
    let found = discover(&mut bench.links()).unwrap().into_iter();
    let found: Vec<_> = found
        .map(|(info, model)| (info.kind, info.path, model.map(|m| m.enum_name)))
        .collect();
    let hid = |path: &str| (TransportKind::Hid, path.to_owned(), Some("TrofeoVision"));
    let bulk = |path: &str| (TransportKind::Bulk, path.to_owned(), None);
    assert_eq!(
        found,
        [bulk("usb-1"), bulk("usb-2"), hid("hid-1"), hid("hid-2")]
    );
}

/// What `UsbPanelsPage` saves of a panel found (`ThermalrightPanelHelper.cs`
/// 141-189): the synthetic identifier of a HID panel and of a disk, and their
/// path as the place; a bulk panel keeps its identifier and position.
#[test]
fn a_found_panel_is_saved_by_the_names_the_original_gives() {
    let chizhu = UsbId::new(0x87ad, 0x70db);
    let mut bulk = bulk_info(r"USB\VID_87AD&PID_70DB\A", "usb-1", chizhu);
    bulk.location = Some("Port_#0001.Hub_#0002".to_owned());
    let pair = |id: &str, place: &str| (id.to_owned(), place.to_owned());
    assert_eq!(
        saved_names(&bulk),
        pair(r"USB\VID_87AD&PID_70DB\A", "Port_#0001.Hub_#0002")
    );
    assert_eq!(
        saved_names(&hid_info("hid-7")),
        pair(r"HID\VID_0416&PID_5302", "hid-7")
    );
    let disk = scsi_disk(DISK_PATH, "USBLCD", "Panel");
    assert_eq!(saved_names(&disk), pair(r"SCSI\USBLCD_Panel", DISK_PATH));
}

/// UI-76: the C# warns of a bulk panel whose driver is not WinUSB
/// (`CheckDriverService`); those no raw driver serves are told too.
#[test]
fn a_panel_with_another_driver_than_winusb_is_told() {
    let chizhu = UsbId::new(0x87ad, 0x70db);
    let ly = UsbId::new(0x0416, 0x5408);
    let driven = |path: &str, id: UsbId, driver: Option<&str>| {
        let mut info = bulk_info(path, path, id);
        info.driver = driver.map(str::to_owned);
        info
    };
    let bench = Bench::chizhu(None);
    connect(
        &bench,
        vec![
            driven("good", chizhu, Some("WINUSB")),
            driven("libusb", chizhu, Some("libusbK")),
            driven("unsaid", chizhu, None),
            // Another panel of the same vendor, not one driven over bulk.
            driven("trofeo", UsbId::new(0x0416, 0x5302), Some("libusb0")),
        ],
    );
    bench.enumerator.set_without_usb_driver(vec![
        driven("bare", ly, None),
        driven("disk", UsbId::new(0x0416, 0x5406), Some("USBSTOR")),
        driven("other", UsbId::new(0x1234, 0x0001), None),
    ]);
    let told: Vec<_> = misdriven(&mut bench.links())
        .unwrap()
        .into_iter()
        .map(|(info, driver)| (info.path, driver))
        .collect();
    let row = |path: &str, driver: &str| (path.to_owned(), driver.to_owned());
    assert_eq!(told, [row("libusb", "libusbK"), row("bare", "none")]);
}
