//! A sensor value shown by one of a list of images.

use super::properties::{self, Layout, Properties};
use super::slot::Slot;
use super::{ImageItem, ItemBase, OpaqueItem, SensorBinding};
use crate::xml::{XmlContent, XmlElement};

const IMAGE_TAG: &str = "ImageDisplayItem";

/// One of the images of a gauge.
#[derive(Debug, Clone, PartialEq)]
pub enum GaugeImage {
    /// `ImageDisplayItem`.
    Image(ImageItem),
    /// Anything else, or an image that could not be read, kept untouched. The program
    /// creates none, though it would read the types derived from the image.
    Opaque(OpaqueItem),
}

impl GaugeImage {
    fn from_element(element: &XmlElement) -> Self {
        let opaque = |problem| {
            Self::Opaque(OpaqueItem {
                element: element.clone(),
                problem,
            })
        };
        if element.name() != IMAGE_TAG || !element.attributes().is_empty() {
            return opaque(None);
        }
        properties::read(element).map_or_else(|problem| opaque(Some(problem)), Self::Image)
    }

    fn to_element(&self) -> XmlElement {
        match self {
            Self::Image(image) => {
                let children = XmlContent::Elements(properties::write(image));
                XmlElement::new(IMAGE_TAG, Vec::new(), children)
            }
            Self::Opaque(image) => image.element.clone(),
        }
    }
}

/// The images held by the `Images` element.
pub(crate) fn read_images(element: &XmlElement) -> Vec<GaugeImage> {
    let children = element.children().iter();
    children.map(GaugeImage::from_element).collect()
}

/// The content of the `Images` element.
pub(crate) fn write_images(images: &[GaugeImage]) -> XmlContent {
    if images.is_empty() {
        return XmlContent::Empty;
    }
    XmlContent::Elements(images.iter().map(GaugeImage::to_element).collect())
}

/// A gauge made of images (`GaugeDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct GaugeItem {
    /// Common properties.
    pub base: ItemBase,
    /// The sensor.
    pub binding: SensorBinding,
    /// Mirrored.
    pub flip_x: bool,
    /// Value of the first image.
    pub min_value: f64,
    /// Value of the last image.
    pub max_value: f64,
    /// Percent; it is the scale of every image, whatever theirs says.
    pub scale: i32,
    /// Images per second while moving towards the value, 0 to jump.
    pub animation_speed: f64,
    /// The images, from the lowest value to the highest.
    pub images: Vec<GaugeImage>,
    /// Width, 0 for that of the image.
    pub width: i32,
    /// Height, 0 for that of the image.
    pub height: i32,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for GaugeItem {
    fn default() -> Self {
        let base = ItemBase {
            name: "Gauge".to_owned(),
            ..ItemBase::default()
        };
        Self {
            base,
            binding: SensorBinding::default(),
            flip_x: false,
            min_value: 0.0,
            max_value: 100.0,
            scale: 100,
            animation_speed: 0.0,
            images: Vec::new(),
            width: 0,
            height: 0,
            layout: Layout::default(),
        }
    }
}

impl Properties for GaugeItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        SensorBinding::NAMES,
        &["FlipX"],
        SensorBinding::VALUE_TYPE,
        &["MinValue", "MaxValue", "Scale", "AnimationSpeed"],
        &["Images", "Width", "Height"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "FlipX" => Slot::Bool(&mut self.flip_x),
            "MinValue" => Slot::Double(&mut self.min_value),
            "MaxValue" => Slot::Double(&mut self.max_value),
            "Scale" => Slot::Int(&mut self.scale),
            "AnimationSpeed" => Slot::Double(&mut self.animation_speed),
            "Images" => Slot::Images(&mut self.images),
            "Width" => Slot::Int(&mut self.width),
            "Height" => Slot::Int(&mut self.height),
            _ => return self.base.slot(name).or_else(|| self.binding.slot(name)),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
