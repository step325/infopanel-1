//! What `data.json` of an external LibreHardwareMonitor turns into.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web.rs"]
mod samples;

use ip_sensors::Value;
use ip_sensors::libre::web::{WebError, WebPage};
use samples::{CURRENT, readings};

/// The identifiers the profiles save, in the order of the C# lists: by hardware type, then
/// by sensor index. Which of two equal ones comes first is deduced.
const IDS: [&str; 10] = [
    "/lpc/it8688e/0/fan/0",
    "/lpc/it8688e/0/fan/1",
    "/amdcpu/0/load/0",
    "/amdcpu/0/factor/0",
    "/amdcpu/0/temperature/2",
    "/gpu-nvidia/0/power/0",
    "/gpu-nvidia/0/smalldata/1",
    "/nvme/0/timespan/0",
    "/nic/%7B8A1F-guid%7D/throughput/7",
    "/lpc/ec/temperature/0",
];

#[test]
fn identifiers_are_the_ones_of_the_library_in_the_order_of_the_c_sharp_lists() {
    let got: Vec<_> = readings(CURRENT).into_iter().map(|(id, _)| id).collect();

    assert_eq!(got, IDS);
}

#[test]
fn name_kind_and_unit_are_those_of_the_helper() {
    let all = readings(CURRENT);

    let got: Vec<_> = [0, 3, 6, 8]
        .iter()
        .map(|&at| (&*all[at].1.name, &*all[at].1.kind, &*all[at].1.unit))
        .collect();
    let expected = [
        ("Fan #1", "Fan", "RPM"),
        ("Bus multiplier", "Factor", "1"),
        ("GPU Memory Used", "SmallData", ""),
        ("Upload Speed", "Throughput", "KB/s"),
    ];
    assert_eq!(got, expected);
}

fn numbers(body: &str, id: &str) -> (f64, f64, f64) {
    let found = readings(body).into_iter().find(|(got, _)| got == id);
    match found.unwrap().1.value {
        Value::Number(n) => {
            assert_eq!(n.average, None);
            (n.now, n.min, n.max)
        }
        other => panic!("not a number: {other:?}"),
    }
}

/// As the helper: a missing number and one that is not finite both read 0.
#[test]
fn numbers_are_the_raw_ones_and_a_missing_or_not_finite_one_reads_zero() {
    let at = |index: usize| numbers(CURRENT, IDS[index]);

    assert_eq!(at(0), (1150.0, 1149.0, 1151.0));
    assert_eq!(at(1), (0.0, 0.0, 0.0));
    assert_eq!(at(2), (0.0, 0.0, 0.0));
    assert_eq!(at(4), (61.625, 60.625, 62.625));
    assert_eq!(at(5), (0.0, 0.0, 0.0));
    assert_eq!(at(8), (3_145_728.0, 3_145_727.0, 3_145_729.0));
    assert_eq!(at(9), (-12.5, -13.5, -11.5));
}

/// Observed: the texts 0.9.6 writes, rounded to the digits of its format. They stay in
/// Celsius and in bytes per second even when its window shows other units.
#[test]
fn the_formatted_raw_texts_of_older_versions_are_read_in_any_culture() {
    for body in [samples::ITALIAN, samples::SWEDISH, samples::RUSSIAN] {
        let at = |index: usize| numbers(body, IDS[index]).0;

        let got = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(at);

        let single = |text: &str| f64::from(text.parse::<f32>().unwrap());
        let expected = [
            1150.0,
            0.0,
            0.0,
            42.0,
            single("61.6"),
            0.0,
            2048.5,
            3600.0,
            3_145_728.0,
            -12.5,
        ];
        assert_eq!(got, expected);
    }
}

/// Observed: only the builds from 0.9.7 declare their version.
#[test]
fn the_releases_that_declare_no_version_are_read() {
    let page = WebPage::parse(samples::ITALIAN).unwrap();

    assert_eq!(page.version, None);
    assert_eq!(readings(samples::ITALIAN).len(), IDS.len());
}

/// Observed: the tree of a program with every category of hardware switched off stops at
/// the computer. It is connected, with nothing to show.
#[test]
fn a_computer_with_no_sensors_is_an_empty_list() {
    for body in [samples::NO_SENSORS, samples::NO_SENSORS_096] {
        let (catalog, readings) = WebPage::parse(body).unwrap().into_readings(1);

        assert!(catalog.hardware.is_empty() && catalog.sensors.is_empty());
        assert!(readings.is_empty());
    }
}

/// Open Hardware Monitor serves the same file with the same icon and no identifiers: what
/// is under the computer is not nothing.
#[test]
fn a_computer_with_only_unrecognised_nodes_is_not_an_empty_list() {
    let body = r#"{"Children":[{"Text":"PC","ImageURL":"images_icon/computer.png",
        "Children":[{"Text":"CPU","ImageURL":"images_icon/cpu.png",
        "Children":[{"Text":"Load","Value":"1 %"}]}]}]}"#;

    assert!(matches!(WebPage::parse(body), Err(WebError::Format(_))));
}

#[test]
fn recognised_hardware_without_sensors_is_an_empty_list() {
    let body = r#"{"Children":[{"ImageURL":"images_icon/computer.png",
        "Children":[{"HardwareId":"/ram","ImageURL":"images_icon/ram.png"}]}]}"#;

    let (catalog, readings) = WebPage::parse(body).unwrap().into_readings(1);

    assert_eq!(catalog.hardware.len(), 1);
    assert!(readings.is_empty());
}

#[test]
fn the_hardware_keeps_its_type_and_its_owner() {
    let page = WebPage::parse(CURRENT).unwrap();

    let (catalog, _) = page.into_readings(7);

    let got: Vec<_> = catalog
        .hardware
        .iter()
        .map(|h| (&*h.id, &*h.kind, h.parent))
        .collect();
    let expected = [
        ("/motherboard", "Motherboard", None),
        ("/lpc/it8688e/0", "SuperIO", Some(0)),
        ("/lpc/ec", "EmbeddedController", Some(0)),
        ("/amdcpu/0", "Cpu", None),
        ("/gpu-nvidia/0", "GpuNvidia", None),
        ("/nic/%7B8A1F-guid%7D", "Network", None),
        ("/nvme/0", "Storage", None),
    ];
    assert_eq!(got, expected);
    assert_eq!(catalog.generation, 7);
    let owners: Vec<_> = catalog.sensors.iter().map(|s| s.hardware).collect();
    assert_eq!(owners, [1, 1, 3, 3, 3, 4, 4, 6, 5, 2]);
    assert_eq!(catalog.sensors[4].index, 2);
}

/// The first node of the tree is named after the PC: nothing keeps it.
#[test]
fn the_name_of_the_computer_is_not_kept() {
    let page = WebPage::parse(CURRENT).unwrap();

    assert_eq!(page.version.as_deref(), Some("0.9.7"));
    assert!(CURRENT.contains("ORACLE-PC"));
    assert!(!format!("{page:?}").contains("ORACLE-PC"));
}
