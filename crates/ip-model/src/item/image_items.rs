//! The image, the image shown for a range of a sensor, and the image whose address a
//! sensor gives.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ImageProperties, ImageType, ItemBase, SensorBinding};

/// A picture or a video (`ImageDisplayItem`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageItem {
    /// Common properties.
    pub base: ItemBase,
    /// Image properties.
    pub image: ImageProperties,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Properties for ImageItem {
    const NAMES: &'static [&'static [&'static str]] = &[ItemBase::NAMES, ImageProperties::NAMES];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        self.base.slot(name).or_else(|| self.image.slot(name))
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}

/// An image shown while a sensor is within two values (`SensorImageDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct SensorImageItem {
    /// Common properties.
    pub base: ItemBase,
    /// Image properties.
    pub image: ImageProperties,
    /// The sensor.
    pub binding: SensorBinding,
    /// Lowest value that shows the image.
    pub threshold1: f64,
    /// Highest value that shows the image.
    pub threshold2: f64,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for SensorImageItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            image: ImageProperties::default(),
            binding: SensorBinding::default(),
            threshold1: 0.0,
            threshold2: 100.0,
            layout: Layout::default(),
        }
    }
}

impl Properties for SensorImageItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        ImageProperties::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
        &["Threshold1", "Threshold2"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Threshold1" => Slot::Double(&mut self.threshold1),
            "Threshold2" => Slot::Double(&mut self.threshold2),
            _ => {
                let common = self.base.slot(name).or_else(|| self.image.slot(name));
                return common.or_else(|| self.binding.slot(name));
            }
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}

/// An image whose address is the text of a sensor (`HttpImageDisplayItem`). `Type` and
/// `ReadOnly` are fixed: whatever `image.image_type` says, `URL` is written.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpImageItem {
    /// Common properties.
    pub base: ItemBase,
    /// Image properties.
    pub image: ImageProperties,
    /// The sensor.
    pub binding: SensorBinding,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for HttpImageItem {
    fn default() -> Self {
        let image = ImageProperties {
            image_type: ImageType::Url,
            ..ImageProperties::default()
        };
        Self {
            base: ItemBase::default(),
            image,
            binding: SensorBinding::default(),
            layout: Layout::default(),
        }
    }
}

impl Properties for HttpImageItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        ImageProperties::NAMES,
        SensorBinding::NAMES,
        SensorBinding::VALUE_TYPE,
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Type" => Slot::Fixed("URL"),
            "ReadOnly" => Slot::Fixed("true"),
            // Not filtered: it may be a `plugin-image://` address.
            "HttpUrl" => Slot::OptionalText(&mut self.image.http_url),
            _ => {
                let common = self.base.slot(name).or_else(|| self.image.slot(name));
                return common.or_else(|| self.binding.slot(name));
            }
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
