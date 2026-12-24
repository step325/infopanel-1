//! The donut, whose radius is a second way of saying its size.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ChartProperties, ItemBase, SensorBinding};

/// What the file said about the radius. The default is that of a new donut.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadRadius {
    /// The `Radius` element.
    value: Option<i32>,
    /// Whether a width, a height, followed it: the program then keeps them.
    after: [bool; 2],
    /// Width and height as read, for a donut that came from a file.
    sides: Option<[i32; 2]>,
}

impl ReadRadius {
    pub(crate) fn read(&mut self, value: i32) {
        (self.value, self.after) = (Some(value), [false; 2]);
    }

    /// What to write for a donut of these sides: the element as read while they have
    /// not changed, otherwise half the width, which is what the program writes.
    pub(crate) fn written(&self, sides: [i32; 2]) -> Option<i32> {
        match self.sides {
            Some(read) if read == sides => self.value,
            _ => Some(sides[0] / 2),
        }
    }
}

/// The value of a sensor as a ring (`DonutDisplayItem`). A new one is rotated by 90
/// degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct DonutItem {
    /// Common properties.
    pub base: ItemBase,
    /// The sensor.
    pub binding: SensorBinding,
    /// Chart properties. The program keeps width and height equal to twice the radius:
    /// see [`super::DisplayItem::normalize`].
    pub chart: ChartProperties,
    /// The `Radius` of the file.
    pub radius: ReadRadius,
    /// Width of the ring, more than zero.
    pub thickness: i32,
    /// Degrees covered, 1 to 360.
    pub span: i32,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for DonutItem {
    fn default() -> Self {
        let base = ItemBase {
            name: "Donut".to_owned(),
            rotation: 90,
            ..ItemBase::default()
        };
        Self {
            base,
            binding: SensorBinding::default(),
            chart: ChartProperties::default(),
            radius: ReadRadius::default(),
            thickness: 10,
            span: 360,
            layout: Layout::default(),
        }
    }
}

impl DonutItem {
    /// The radius as it will be written; half the width when there is none to write.
    pub fn radius(&self) -> i32 {
        let sides = [self.chart.width, self.chart.height];
        self.radius.written(sides).unwrap_or(sides[0] / 2)
    }

    /// What the setter of `Radius` does while the program reads the file: both sides
    /// become twice the radius, unless the file sets one after it.
    pub(crate) fn apply_radius(&mut self) {
        let read = std::mem::take(&mut self.radius);
        // .NET multiplies without overflow checks, and the sides refuse what is left.
        let side = read.value.map_or(0, |radius| radius.wrapping_mul(2));
        if side <= 0 {
            return;
        }
        if !read.after[0] {
            self.chart.width = side;
        }
        if !read.after[1] {
            self.chart.height = side;
        }
    }
}

impl Properties for DonutItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
        ChartProperties::NAMES,
        &["Radius", "Thickness", "Span"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        let sides = [self.chart.width, self.chart.height];
        Some(match name {
            "Width" => Slot::Side(&mut self.chart.width, &mut self.radius.after[0]),
            "Height" => Slot::Side(&mut self.chart.height, &mut self.radius.after[1]),
            "Radius" => Slot::Radius(&mut self.radius, sides),
            "Thickness" => Slot::Positive(&mut self.thickness),
            "Span" => Slot::Span(&mut self.span),
            _ => {
                let common = self.base.slot(name).or_else(|| self.binding.slot(name));
                return common.or_else(|| self.chart.slot(name));
            }
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }

    fn finish_read(&mut self) {
        self.radius.sides = Some([self.chart.width, self.chart.height]);
    }
}
