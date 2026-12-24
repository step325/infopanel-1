//! A drawn shape. The program validates none of its properties.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{GradientType, ItemBase, ShapeType};

/// A shape with frame, fill and gradient (`ShapeDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeItem {
    /// Common properties.
    pub base: ItemBase,
    /// Outline (`Type`).
    pub shape_type: ShapeType,
    /// Width.
    pub width: i32,
    /// Height.
    pub height: i32,
    /// Radius of the corners.
    pub corner_radius: i32,
    /// Draws the frame.
    pub show_frame: bool,
    /// Width of the frame.
    pub frame_thickness: i32,
    /// Color of the frame.
    pub frame_color: String,
    /// Fills the shape.
    pub show_fill: bool,
    /// Color of the fill.
    pub fill_color: String,
    /// Draws the gradient.
    pub show_gradient: bool,
    /// First color of the gradient.
    pub gradient_color: String,
    /// Second color of the gradient.
    pub gradient_color2: String,
    /// How the gradient runs.
    pub gradient_type: GradientType,
    /// Degrees of the gradient.
    pub gradient_angle: i32,
    /// Degrees per second, 0 to stay still.
    pub gradient_animation_speed: i32,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for ShapeItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            shape_type: ShapeType::Rectangle,
            width: 100,
            height: 100,
            corner_radius: 25,
            show_frame: true,
            frame_thickness: 5,
            frame_color: "#FFFF0000".to_owned(),
            show_fill: true,
            fill_color: "#FFFF0000".to_owned(),
            show_gradient: true,
            gradient_color: "#FF00FF00".to_owned(),
            gradient_color2: "#FF0000FF".to_owned(),
            gradient_type: GradientType::Linear,
            gradient_angle: 0,
            gradient_animation_speed: 300,
            layout: Layout::default(),
        }
    }
}

impl ShapeItem {
    const OWN: &'static [&'static str] = &[
        "Type",
        "Width",
        "Height",
        "CornerRadius",
        "ShowFrame",
        "FrameThickness",
        "FrameColor",
        "ShowFill",
        "FillColor",
        "ShowGradient",
        "GradientColor",
        "GradientColor2",
        "GradientType",
        "GradientAngle",
        "GradientAnimationSpeed",
    ];
}

impl Properties for ShapeItem {
    const NAMES: &'static [&'static [&'static str]] = &[ItemBase::NAMES, Self::OWN];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Type" => Slot::Enum(&mut self.shape_type),
            "Width" => Slot::Int(&mut self.width),
            "Height" => Slot::Int(&mut self.height),
            "CornerRadius" => Slot::Int(&mut self.corner_radius),
            "ShowFrame" => Slot::Bool(&mut self.show_frame),
            "FrameThickness" => Slot::Int(&mut self.frame_thickness),
            "FrameColor" => Slot::Text(&mut self.frame_color),
            "ShowFill" => Slot::Bool(&mut self.show_fill),
            "FillColor" => Slot::Text(&mut self.fill_color),
            "ShowGradient" => Slot::Bool(&mut self.show_gradient),
            "GradientColor" => Slot::Text(&mut self.gradient_color),
            "GradientColor2" => Slot::Text(&mut self.gradient_color2),
            "GradientType" => Slot::Enum(&mut self.gradient_type),
            "GradientAngle" => Slot::Int(&mut self.gradient_angle),
            "GradientAnimationSpeed" => Slot::Int(&mut self.gradient_animation_speed),
            _ => return self.base.slot(name),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
