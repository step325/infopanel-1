//! The value of a sensor shown as text.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ItemBase, SensorBinding, TextStyle};

/// The value of a sensor, written as text (`SensorDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct SensorItem {
    /// Common properties.
    pub base: ItemBase,
    /// Text properties.
    pub style: TextStyle,
    /// The sensor.
    pub binding: SensorBinding,
    /// First threshold; thresholds act when one is above zero.
    pub threshold1: f64,
    /// Color at or above the first threshold.
    pub threshold1_color: String,
    /// Second threshold.
    pub threshold2: f64,
    /// Color at or above the second threshold.
    pub threshold2_color: String,
    /// Puts the name before the value.
    pub show_name: bool,
    /// Unit used instead of the sensor's.
    pub unit: String,
    /// Uses `unit`.
    pub override_unit: bool,
    /// Writes the unit.
    pub show_unit: bool,
    /// Scales value and unit (K, M, G).
    pub auto_scale: bool,
    /// Puts a space before the unit.
    pub separate_unit_with_space: bool,
    /// Uses `precision`.
    pub override_precision: bool,
    /// Number of decimals.
    pub precision: i32,
    /// Groups the digits.
    pub show_thousands_separator: bool,
    /// Added to the value.
    pub addition_modifier: f64,
    /// Takes the absolute value of the result.
    pub absolute_addition: bool,
    /// Multiplies the value.
    pub multiplication_modifier: f64,
    /// Divides instead of multiplying.
    pub division_toggle: bool,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for SensorItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            style: TextStyle::default(),
            binding: SensorBinding::default(),
            threshold1: 0.0,
            threshold1_color: "#000000".to_owned(),
            threshold2: 0.0,
            threshold2_color: "#000000".to_owned(),
            show_name: false,
            unit: String::new(),
            override_unit: false,
            show_unit: true,
            auto_scale: false,
            separate_unit_with_space: false,
            override_precision: false,
            precision: 0,
            show_thousands_separator: false,
            addition_modifier: 0.0,
            absolute_addition: true,
            multiplication_modifier: 1.0,
            division_toggle: false,
            layout: Layout::default(),
        }
    }
}

impl SensorItem {
    const OWN: &'static [&'static str] = &[
        "Threshold1",
        "Threshold1Color",
        "Threshold2",
        "Threshold2Color",
        "ShowName",
        "Unit",
        "OverrideUnit",
        "ShowUnit",
        "AutoScale",
        "SeparateUnitWithSpace",
        "OverridePrecision",
        "Precision",
        "ShowThousandsSeparator",
        "AdditionModifier",
        "AbsoluteAddition",
        "MultiplicationModifier",
        "DivisionToggle",
    ];

    fn own_slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Threshold1" => Slot::Double(&mut self.threshold1),
            "Threshold1Color" => Slot::Text(&mut self.threshold1_color),
            "Threshold2" => Slot::Double(&mut self.threshold2),
            "Threshold2Color" => Slot::Text(&mut self.threshold2_color),
            "ShowName" => Slot::Bool(&mut self.show_name),
            "Unit" => Slot::Text(&mut self.unit),
            "OverrideUnit" => Slot::Bool(&mut self.override_unit),
            "ShowUnit" => Slot::Bool(&mut self.show_unit),
            "AutoScale" => Slot::Bool(&mut self.auto_scale),
            "SeparateUnitWithSpace" => Slot::Bool(&mut self.separate_unit_with_space),
            "OverridePrecision" => Slot::Bool(&mut self.override_precision),
            "Precision" => Slot::Int(&mut self.precision),
            "ShowThousandsSeparator" => Slot::Bool(&mut self.show_thousands_separator),
            "AdditionModifier" => Slot::Double(&mut self.addition_modifier),
            "AbsoluteAddition" => Slot::Bool(&mut self.absolute_addition),
            "MultiplicationModifier" => Slot::Double(&mut self.multiplication_modifier),
            "DivisionToggle" => Slot::Bool(&mut self.division_toggle),
            _ => return None,
        })
    }
}

impl Properties for SensorItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        TextStyle::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
        Self::OWN,
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        if Self::OWN.contains(&name) {
            return self.own_slot(name);
        }
        let common = self.base.slot(name).or_else(|| self.style.slot(name));
        common.or_else(|| self.binding.slot(name))
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
