//! The lookups of `ThermalrightPanelModelDatabase.cs`.
//!
//! Its fallback from the `PM` byte to a resolution alone never fires, each of
//! its values having a model already, and is not ported.

use super::{MODELS, ThermalrightModel};

/// The first model that passes.
fn first(wanted: impl Fn(&ThermalrightModel) -> bool) -> Option<&'static ThermalrightModel> {
    MODELS.iter().find(|model| wanted(model))
}

/// The enum name in the table of `GetModelByChiZhuPM`.
const fn chizhu_name(pm: u8, sub: u8) -> Option<&'static str> {
    Some(match (pm, sub) {
        (1, 48) | (63 | 64, 1) => "LM22",
        (1, 49) | (65 | 66, 1 | 2) => "LF14",
        (3, _) => "CoreVision",
        (4, 1) => "HyperVision",
        (4, 2) => "RP130Vision",
        (4, 3) => "LM16SE",
        (4, 4) => "LF10V",
        (4, 5) => "LM19SE",
        (4, 0x2e) => "PhantomSpirit120Vision",
        (5, _) => "MjolnirVision",
        (6, 1) => "FrozenWarframeUltra",
        (6, _) => "FrozenVisionV2",
        (7 | 14, 2) => "MjolnirVisionPro",
        (7 | 14, _) => "StreamVision",
        (9, 5..) | (11, 0..=5 | 7..) => "LF19",
        (9, _) => "LC2JD",
        (10, 5) => "LF16",
        (10, 6) => "LF18",
        (10, 7) => "LD6",
        (10, _) => "LC3",
        (11, 6) => "LD8",
        (12, _) => "LF17",
        (13, _) | (17, 0..=1 | 3..) => "PC1",
        (15, 1) => "LC7",
        (15, _) => "LC8",
        (16, _) => "CZ2",
        (17, 2) => "LC9",
        (32, _) => "ChiZhuVision320x320",
        (63 | 64, 2) => "LM27",
        (63 | 64, 3) => "LM30",
        (65, 3 | 5) | (66, 3 | 4) => "LD7",
        (65, 4) => "LD10",
        (68, _) => "LM24",
        (69, 2) => "LD9",
        (128, _) => "LM24B",
        (129, _) => "GrandVisionBulk",
        _ => return None,
    })
}

impl ThermalrightModel {
    /// The model the settings file names; `TrofeoVision686` is its old name of
    /// the 6.86". None for `Unknown`.
    #[must_use]
    pub fn from_enum_name(name: &str) -> Option<&'static Self> {
        let name = match name {
            "TrofeoVision686" => "TrofeoVision",
            other => other,
        };
        first(|model| model.enum_name == name)
    }

    /// From the `PM` and `SUB` bytes of a ChiZhu answer.
    #[must_use]
    pub fn by_chizhu_bytes(pm: u8, sub: u8) -> Option<&'static Self> {
        Self::from_enum_name(chizhu_name(pm, sub)?)
    }

    /// From the `PM` and `SUB` bytes of a Trofeo answer: the model of both,
    /// else that of `PM` which names no `SUB`.
    #[must_use]
    pub fn by_hid_bytes(pm: u8, sub: u8) -> Option<&'static Self> {
        first(|model| model.pm == Some(pm) && model.sub == Some(sub))
            .or_else(|| first(|model| model.pm == Some(pm) && model.sub.is_none()))
    }

    /// The first model with this identifier.
    #[must_use]
    pub fn by_identifier(identifier: &str) -> Option<&'static Self> {
        first(|model| model.identifier == identifier)
    }

    /// The model with this identifier and this `SUB` byte.
    #[must_use]
    pub fn by_identifier_and_sub(identifier: &str, sub: u8) -> Option<&'static Self> {
        first(|model| model.identifier == identifier && model.sub == Some(sub))
    }
}
