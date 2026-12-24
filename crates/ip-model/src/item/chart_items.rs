//! The graph and the bar.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ChartProperties, GraphType, ItemBase, SensorBinding};

fn named(name: &str) -> ItemBase {
    ItemBase {
        name: name.to_owned(),
        ..ItemBase::default()
    }
}

/// The history of a sensor (`GraphDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct GraphItem {
    /// Common properties.
    pub base: ItemBase,
    /// The sensor.
    pub binding: SensorBinding,
    /// Chart properties.
    pub chart: ChartProperties,
    /// Line or columns (`Type`).
    pub graph_type: GraphType,
    /// Width of the line or of a column, more than zero.
    pub thickness: i32,
    /// Pixels between two values, more than zero.
    pub step: i32,
    /// Fills under the line.
    pub fill: bool,
    /// Color of that fill.
    pub fill_color: String,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for GraphItem {
    fn default() -> Self {
        Self {
            base: named("Graph"),
            binding: SensorBinding::default(),
            chart: ChartProperties::default(),
            graph_type: GraphType::Line,
            thickness: 2,
            step: 4,
            fill: true,
            fill_color: "#3C888DFF".to_owned(),
            layout: Layout::default(),
        }
    }
}

impl Properties for GraphItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
        ChartProperties::NAMES,
        &["Type", "Thickness", "Step", "Fill", "FillColor"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Type" => Slot::Enum(&mut self.graph_type),
            "Thickness" => Slot::Positive(&mut self.thickness),
            "Step" => Slot::Positive(&mut self.step),
            "Fill" => Slot::Bool(&mut self.fill),
            "FillColor" => Slot::CheckedColor(&mut self.fill_color),
            _ => {
                let common = self.base.slot(name).or_else(|| self.binding.slot(name));
                return common.or_else(|| self.chart.slot(name));
            }
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}

/// The value of a sensor as a bar (`BarDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct BarItem {
    /// Common properties.
    pub base: ItemBase,
    /// The sensor.
    pub binding: SensorBinding,
    /// Chart properties.
    pub chart: ChartProperties,
    /// Fills with a gradient.
    pub gradient: bool,
    /// Its other color.
    pub gradient_color: String,
    /// Radius of the corners.
    pub corner_radius: i32,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for BarItem {
    fn default() -> Self {
        Self {
            base: named("Bar"),
            binding: SensorBinding::default(),
            chart: ChartProperties::default(),
            gradient: true,
            gradient_color: "#3B3B3B".to_owned(),
            corner_radius: 0,
            layout: Layout::default(),
        }
    }
}

impl Properties for BarItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
        ChartProperties::NAMES,
        &["Gradient", "GradientColor", "CornerRadius"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Gradient" => Slot::Bool(&mut self.gradient),
            "GradientColor" => Slot::CheckedColor(&mut self.gradient_color),
            "CornerRadius" => Slot::Int(&mut self.corner_radius),
            _ => {
                let common = self.base.slot(name).or_else(|| self.binding.slot(name));
                return common.or_else(|| self.chart.slot(name));
            }
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
