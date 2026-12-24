//! The model tables against `TuringPanelModelDatabase.cs` and
//! `LianLiPanelModelDatabase.cs`, as printed by `tools/oracle/turing`.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;

use common::vectors;
use ip_panels::{DesUsbModel, lianli, turing_usb};
use ip_transport::{DeviceInfo, FakeEnumerator, TransportKind, UsbId};

fn expected(family: &str) -> Vec<String> {
    let rows = vectors(include_str!("data/cipher/models.txt")).into_iter();
    rows.filter(|row| row[0] == family)
        .map(|row| row[1..].join(" "))
        .collect()
}

fn printed(models: &[DesUsbModel]) -> Vec<String> {
    models
        .iter()
        .map(|m| {
            let (id, size) = (m.usb_id(), (m.width, m.height));
            format!(
                "{} {:04x} {:04x} {} {} {}",
                m.enum_name, id.vendor, id.product, size.0, size.1, m.name
            )
        })
        .collect()
}

#[test]
fn the_tables_are_those_of_the_csharp() {
    assert_eq!(printed(&turing_usb::MODELS), expected("turing"));
    assert_eq!(printed(&lianli::MODELS), expected("lianli"));
}

fn listed(product: u16, id: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Bulk, id, id);
    info.usb_id = Some(UsbId::new(0x1cbe, product));
    info
}

// Both families share the vendor: the product alone tells them apart.
#[test]
fn a_search_keeps_the_devices_of_its_own_family() {
    let enumerator = FakeEnumerator::new();
    let devices = vec![
        listed(0xa092, "a"),
        listed(0x0092, "b"),
        listed(0xa0ff, "c"),
    ];
    enumerator.set_devices(devices);
    let mut listing = enumerator.clone();
    let turing = turing_usb::discover(&mut listing).unwrap();
    let found: Vec<_> = turing
        .iter()
        .map(|(d, m)| (&*d.path, m.enum_name))
        .collect();
    assert_eq!(found, [("b", "REV_92INCH_USB")]);
    let lian_li = lianli::discover(&mut listing).unwrap();
    let found: Vec<_> = lian_li
        .iter()
        .map(|(d, m)| (&*d.path, m.enum_name))
        .collect();
    assert_eq!(found, [("a", "UniversalScreen92Inch")]);
}
