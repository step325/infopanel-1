//! The models as the page shows them.

use ip_ui::PanelFamily::{Beada, Jl, Jonsbo, LianLi, Thermalright, Thermaltake, Turing, Vmax};

use super::model_info;

/// 05-18, 06-24, 06-26: name and size of the saved model of every family.
#[test]
fn every_family_knows_its_models() {
    let found = |family, name| {
        let found = model_info(family, name, false);
        found.unwrap_or_else(|| panic!("{family:?} {name} is not known"))
    };
    let serial = found(Turing, "TURING_3_5");
    assert_eq!(serial.name, "Turing Smart Screen 3.5\"");
    assert_eq!((serial.width, serial.height), (320, 480));
    assert!(!serial.jpeg_quality);
    assert!(found(Turing, "REV_88INCH_USB").jpeg_quality);
    assert!(
        found(Thermalright, "TrofeoVision916")
            .name
            .starts_with("Thermalright ")
    );
    let cut = model_info(Thermalright, "TrofeoVision916", true).unwrap();
    assert_eq!(cut.height, 462);
    assert_eq!(found(Jonsbo, "DS339").height, 960);
    assert_eq!(found(Jonsbo, "DS916").name, "Jonsbo DS916");
    assert_eq!(found(Jl, "ChillArc360").name, "JL Chill Arc 360");
    assert_eq!(found(Vmax, "Vmax46Inch").width, 320);
    for (family, name) in [(Beada, "?"), (LianLi, "?"), (Thermaltake, "?")] {
        assert!(model_info(family, name, false).is_none());
    }
}
