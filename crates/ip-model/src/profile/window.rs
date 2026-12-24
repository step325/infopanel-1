//! The monitor a profile window belongs to.

use crate::ItemError;
use crate::field::Field;
use crate::item::properties::{self, Layout, Properties};
use crate::item::slot::Slot;
use crate::xml::{XmlContent, XmlElement};

/// `TargetWindow`: where the monitor was when the window was placed on it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetWindow {
    /// Left edge of the monitor.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width of the monitor.
    pub width: i32,
    /// Height.
    pub height: i32,
    /// System name of the monitor, such as `\\.\DISPLAY2`.
    pub device_name: Option<String>,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Properties for TargetWindow {
    const NAMES: &'static [&'static [&'static str]] =
        &[&["X", "Y", "Width", "Height", "DeviceName"]];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "X" => Slot::Int(&mut self.x),
            "Y" => Slot::Int(&mut self.y),
            "Width" => Slot::Int(&mut self.width),
            "Height" => Slot::Int(&mut self.height),
            "DeviceName" => Slot::OptionalText(&mut self.device_name),
            _ => return None,
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}

/// .NET ignores `xsi:nil` here: an element always makes a window.
impl Field for Option<TargetWindow> {
    fn read(&mut self, element: &XmlElement) -> Result<(), ItemError> {
        *self = Some(properties::read(element)?);
        Ok(())
    }

    fn write(&self, name: &str) -> Option<XmlElement> {
        let children = XmlContent::Elements(properties::write(self.as_ref()?));
        Some(XmlElement::new(name, Vec::new(), children))
    }
}
