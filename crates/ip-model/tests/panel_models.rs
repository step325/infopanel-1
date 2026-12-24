//! The enums a panel device saves.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]
mod common;

use common::text_of;
use ip_model::{
    BeadaPanelModel, DisplayMask, JlPanelModel, JonsboPanelModel, LcdRotation, LianLiPanelModel,
    Listed, ThermalrightPanelModel, ThermaltakePanelModel, TuringPanelModel, VmaxPanelModel,
    read_settings, write_settings,
};

/// Whether the member is known here, under this very name.
fn known(enumeration: &str, name: &str) -> bool {
    macro_rules! check {
        ($($csharp:literal => $rust:ident,)+) => {
            match enumeration {
                $($csharp => {
                    let value = $rust::from_xml(name);
                    !matches!(value, $rust::Unknown(_)) && value.as_xml() == name
                })+
                other => panic!("{other}"),
            }
        };
    }
    check! {
        "LCD_ROTATION" => LcdRotation,
        "BeadaPanelModel" => BeadaPanelModel,
        "TuringPanelModel" => TuringPanelModel,
        "LianLiPanelModel" => LianLiPanelModel,
        "ThermalrightPanelModel" => ThermalrightPanelModel,
        "ThermalrightDisplayMask" => DisplayMask,
        "ThermaltakePanelModel" => ThermaltakePanelModel,
        "JlPanelModel" => JlPanelModel,
        "JonsboPanelModel" => JonsboPanelModel,
        "VmaxPanelModel" => VmaxPanelModel,
    }
}

/// Observed: every member the Windows program declares, by the name .NET writes.
#[test]
fn every_member_of_dotnet_is_known() {
    let table = text_of("oracle/config/panel_enums.tsv");
    for line in table.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [enumeration, declared, written] = fields[..] else {
            panic!("{line}");
        };
        assert!(known(enumeration, written), "{line}");
        assert!(known(enumeration, declared), "{line}");
    }
    assert_eq!(table.lines().count(), 127);
}

/// Observed: .NET refuses these files (`read_settings_devices_unknown_model` and
/// `_numeric_rotation`). Deduced: the names of the Linux port, taken from its sources,
/// and anything else unknown are read and written back as they are.
#[test]
fn unknown_members_are_kept_byte_for_byte() {
    let source = text_of("oracle/config/settings_devices_custom.xml")
        .replace(">Unknown</Model>", ">ValkyrieV360</Model>")
        .replace(">AsrockPhantomGaming360LCD<", ">AsrockSteelLegend360LCD<")
        .replace(">LC5<", ">Nope<")
        .replace(">RoundedLeft<", ">Square<")
        .replace(">Rotate270FlipNone<", ">1<")
        .replacen(
            "<Brightness>75</Brightness>",
            "<Brightness>75</Brightness>\r\n      <TargetFrameRate>20</TargetFrameRate>",
            1,
        );
    let settings = read_settings(source.as_bytes()).unwrap();
    let devices = &settings.devices;
    let vmax = devices.vmax[0].known().unwrap();
    assert_eq!(vmax.model, VmaxPanelModel::Unknown("ValkyrieV360".into()));
    let thermalright = devices.thermalright[0].known().unwrap();
    assert_eq!(
        thermalright.model,
        ThermalrightPanelModel::Unknown("Nope".into())
    );
    assert!(matches!(devices.thermaltake[0], Listed::Known(_)));
    assert_eq!(
        String::from_utf8(write_settings(&settings)).unwrap(),
        source
    );
}
