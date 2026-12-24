//! What the setters of the C# classes change while the program reads a file. Reading
//! here is faithful, so that an untouched file is written back as it was; whoever shows
//! or edits the items asks for these effects first.

use super::{DisplayItem, DonutItem, GaugeImage, GaugeItem};
use crate::DisplayItems;

/// The mark the color setters put in front of a text that lacks it.
pub(crate) fn mark<'a>(colors: impl IntoIterator<Item = &'a mut String>) {
    for color in colors {
        if !color.starts_with('#') {
            color.insert(0, '#');
        }
    }
}

fn donut(donut: &mut DonutItem) {
    donut.apply_radius();
    mark(donut.chart.colors_mut());
}

fn gauge(gauge: &mut GaugeItem) {
    let images = gauge.images.iter_mut().filter_map(|image| match image {
        GaugeImage::Image(image) => Some(&mut image.image.layer_color),
        GaugeImage::Opaque(_) => None,
    });
    mark(images);
}

impl DisplayItem {
    /// Makes the item what the program holds after reading it: colors get their `#`
    /// where the program adds it, the radius of a donut imposes its size, and a group
    /// drops a number of items that the program counts again. The items of a group and
    /// the images of a gauge are included.
    pub fn normalize(&mut self) {
        match self {
            Self::Text(it) => mark([&mut it.style.color]),
            Self::Clock(it) => mark([&mut it.style.color]),
            Self::Calendar(it) => mark([&mut it.style.color]),
            Self::TableSensor(it) => mark([&mut it.style.color]),
            Self::Sensor(it) => mark([
                &mut it.style.color,
                &mut it.threshold1_color,
                &mut it.threshold2_color,
            ]),
            Self::Image(it) => mark([&mut it.image.layer_color]),
            Self::HttpImage(it) => mark([&mut it.image.layer_color]),
            Self::SensorImage(it) => mark([&mut it.image.layer_color]),
            Self::Gauge(it) => gauge(it),
            Self::Graph(it) => {
                mark(it.chart.colors_mut());
                mark([&mut it.fill_color]);
            }
            Self::Bar(it) => {
                mark(it.chart.colors_mut());
                mark([&mut it.gradient_color]);
            }
            Self::Donut(it) => donut(it),
            Self::Group(it) => {
                it.read_count.normalize();
                it.items.iter_mut().for_each(Self::normalize);
            }
            // The program takes their colors as they are.
            Self::Shape(_) | Self::Guide(_) | Self::Opaque(_) => {}
        }
    }
}

impl DisplayItems {
    /// [`DisplayItem::normalize`] on every item.
    pub fn normalize(&mut self) {
        self.items.iter_mut().for_each(DisplayItem::normalize);
    }
}
