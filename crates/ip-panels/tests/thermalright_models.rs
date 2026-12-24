//! The 69 models and every lookup, against what `tools/oracle/thermalright` got
//! from the original database.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

use ip_panels::thermalright::{MODELS, Pixels, Protocol, ThermalrightModel, Transport};

const TABLE: &str = include_str!("data/thermalright/models.txt");
const LOOKUPS: &str = include_str!("data/thermalright/lookups.txt");

fn row(model: &ThermalrightModel) -> String {
    let byte = |value: Option<u8>| value.map_or("-".to_owned(), |v| v.to_string());
    let transport = match model.transport {
        Transport::WinUsb => "WinUsb",
        Transport::Hid => "Hid",
        Transport::Scsi => "Scsi",
    };
    let protocol = match model.protocol {
        Protocol::ChiZhu => "ChiZhu",
        Protocol::Trofeo => "Trofeo",
        Protocol::TrofeoBulk => "TrofeoBulk",
        Protocol::TrofeoBulkLy1 => "TrofeoBulkLY1",
        Protocol::Ali => "Ali",
    };
    let pixels = match model.pixels {
        Pixels::Jpeg => "Jpeg",
        Pixels::Rgb565 => "Rgb565",
        Pixels::Rgb565BigEndian => "Rgb565BigEndian",
    };
    let (name, identifier) = (model.name, model.identifier);
    format!(
        "{}|{name}|{identifier}|{}|{}|{:04x}|{:04x}|{transport}|{protocol}|{pixels}|{}|{}",
        model.enum_name,
        model.width,
        model.height,
        model.usb.vendor,
        model.usb.product,
        byte(model.pm),
        byte(model.sub),
    )
}

#[test]
fn the_table_is_that_of_the_original_in_its_order() {
    let ours: Vec<String> = MODELS.iter().map(row).collect();
    assert_eq!(ours, TABLE.lines().collect::<Vec<_>>());
}

/// "key first last model", for the runs of equal answers.
fn runs(key: &str, ask: impl Fn(u8) -> Option<&'static ThermalrightModel>) -> Vec<String> {
    let mut lines = Vec::new();
    let name = |sub: u8| ask(sub).map(|model| model.enum_name);
    let mut first = 0;
    for sub in 0..=255_u8 {
        if sub < 255 && name(sub + 1) == name(first) {
            continue;
        }
        if let Some(model) = name(first) {
            lines.push(format!("{key} {first} {sub} {model}"));
        }
        first = sub.wrapping_add(1);
    }
    lines
}

#[test]
fn every_pm_and_sub_pair_and_identifier_finds_what_the_original_finds() {
    let mut ours = Vec::new();
    for pm in 0..=255_u8 {
        ours.extend(runs(&format!("chizhu {pm}"), |sub| {
            ThermalrightModel::by_chizhu_bytes(pm, sub)
        }));
        ours.extend(runs(&format!("hid {pm}"), |sub| {
            ThermalrightModel::by_hid_bytes(pm, sub)
        }));
    }
    let mut identifiers: Vec<&str> = Vec::new();
    for model in &MODELS {
        let id = model.identifier;
        if !id.is_empty() && !identifiers.contains(&id) {
            identifiers.push(id);
        }
    }
    identifiers.extend(["sscrm-v1", "SSCRM-V9"]);
    for id in identifiers {
        let found = ThermalrightModel::by_identifier(id).map_or("-", |m| m.enum_name);
        ours.push(format!("identifier {id} {found}"));
        ours.extend(runs(&format!("identifier-sub {id}"), |sub| {
            ThermalrightModel::by_identifier_and_sub(id, sub)
        }));
    }
    // The resolution-only fallback of the C# would show as a line of its own:
    // there is none, so it is not ported.
    assert_eq!(ours, LOOKUPS.lines().collect::<Vec<_>>());
}

#[test]
fn a_name_of_the_settings_finds_its_model_and_so_does_the_old_alias() {
    for model in &MODELS {
        let found = ThermalrightModel::from_enum_name(model.enum_name);
        assert_eq!(found, Some(model));
    }
    let alias = ThermalrightModel::from_enum_name("TrofeoVision686");
    assert_eq!(alias.map(|m| m.enum_name), Some("TrofeoVision"));
    assert_eq!(ThermalrightModel::from_enum_name("Unknown"), None);
}
