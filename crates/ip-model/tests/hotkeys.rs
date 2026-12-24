//! Hotkeys: the bindings of `settings.xml` and the meaning of their texts.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]
mod common;

use common::{data, text_of};
use ip_model::{Guid, HotkeyBinding, Key, Listed, Modifiers, read_settings, write_settings};

fn bindings(name: &str) -> Vec<HotkeyBinding> {
    let settings = read_settings(&data(name)).unwrap();
    let known = settings.hotkey_bindings.iter().filter_map(Listed::known);
    known.cloned().collect()
}

/// The rows of a table of the oracle, split at tabs.
fn table(name: &str) -> Vec<Vec<String>> {
    let text = text_of(&format!("oracle/config/{name}.tsv"));
    let row = |line: &str| line.split('\t').map(str::to_owned).collect();
    text.lines().map(row).collect()
}

fn bits(modifiers: Modifiers) -> u8 {
    u8::from(modifiers.alt)
        + 2 * u8::from(modifiers.control)
        + 4 * u8::from(modifiers.shift)
        + 8 * u8::from(modifiers.windows)
}

/// Observed: two modifiers are separated by a space, and `Key.Enter` is `Return`.
#[test]
fn a_binding_has_the_shape_dotnet_writes() {
    let found = bindings("oracle/config/settings_custom.xml");
    let first = &found[0];
    assert_eq!(
        (first.modifier_keys.as_str(), first.key.as_str()),
        ("Alt Control", "F12")
    );
    assert_eq!(first.device_type, "Thermalright");
    assert_eq!(first.device_id, r"USB\VID_0416&PID_5302\A<1>");
    assert_eq!(first.device_location, "usbdev3.9");
    let guid: Guid = "b1480583-5510-4f08-9ecb-acc427ab1afe".parse().unwrap();
    assert_eq!(first.profile_guid, guid);
    assert_eq!(found[1].modifier_keys, "Alt Control Shift Windows");
    assert_eq!(found[1].key, "Return");
    let new = HotkeyBinding::default();
    assert_eq!(
        found[2],
        HotkeyBinding {
            layout: found[2].layout.clone(),
            ..new
        }
    );
}

/// Observed: all sixteen combinations.
#[test]
fn modifiers_are_written_and_read_as_dotnet_does() {
    for row in table("modifiers") {
        let value: u8 = row[0].parse().unwrap();
        let read = Modifiers::from_xml(&row[1]).unwrap();
        assert_eq!((bits(read), read.to_xml()), (value, row[1].clone()));
    }
}

/// Observed, but for the commas: .NET refuses them and the Linux port expects them, so
/// they are read here.
#[test]
fn modifier_texts_are_understood() {
    for row in table("modifier_reads") {
        let text = row[0].replace("\\t", "\t").replace("\\n", "\n");
        let read = Modifiers::from_xml(&text).map(|m| bits(m).to_string());
        let expected = match text.as_str() {
            "Control, Alt" | "Control,Alt" => Some("3".to_owned()),
            _ => Some(row[1].clone()).filter(|value| value != "error"),
        };
        assert_eq!(read, expected, "{text:?}");
    }
}

/// Observed: every member of the WPF enum, its value and the name written for it.
#[test]
fn every_key_name_is_known() {
    let rows = table("keys");
    assert_eq!(rows.len(), 202);
    for row in rows {
        let key = Key::from_xml(&row[0]).unwrap_or_else(|| panic!("{row:?}"));
        assert_eq!(key.value().to_string(), row[1], "{row:?}");
        assert_eq!(key.name(), row[2], "{row:?}");
    }
    for row in table("key_reads") {
        let read = Key::from_xml(&row[0]).map(|key| key.value().to_string());
        let expected = Some(row[1].clone()).filter(|value| value != "error");
        assert_eq!(read, expected, "{row:?}");
    }
}

/// Deduced: a name this port does not know stays as it is, and a binding that cannot
/// be read is kept without losing the others.
#[test]
fn what_cannot_be_understood_is_kept() {
    let source = text_of("oracle/config/settings_custom.xml")
        .replace("<Key>F12<", "<Key>F99<")
        .replace("00010203-0405-0607-0809-0a0b0c0d0e0f", "nobody");
    let settings = read_settings(source.as_bytes()).unwrap();
    assert!(matches!(&settings.hotkey_bindings[0], Listed::Known(b) if b.key == "F99"));
    assert!(matches!(&settings.hotkey_bindings[1], Listed::Opaque(o) if o.problem().is_some()));
    assert_eq!(
        String::from_utf8(write_settings(&settings)).unwrap(),
        source
    );
}
