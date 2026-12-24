//! What the graph, the bar and the donut share (`ChartDisplayItem`), besides the sensor.

use super::slot::Slot;

/// The properties of `ChartDisplayItem`. Colors are the text of the file; one SkiaSharp
/// does not read is ignored.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartProperties {
    /// Value at the bottom of the scale.
    pub min_value: i32,
    /// Value at the top of the scale.
    pub max_value: i32,
    /// Takes the scale from the values.
    pub auto_value: bool,
    /// Width, more than zero.
    pub width: i32,
    /// Height, more than zero.
    pub height: i32,
    /// Mirrored.
    pub flip_x: bool,
    /// Draws a frame.
    pub frame: bool,
    /// Its color.
    pub frame_color: String,
    /// Fills the background.
    pub background: bool,
    /// Its color.
    pub background_color: String,
    /// Color of the values.
    pub color: String,
    /// First threshold, `None` when empty.
    pub threshold: Option<f64>,
    /// Color from the first threshold.
    pub threshold_color: String,
    /// Second threshold, `None` when empty.
    pub threshold2: Option<f64>,
    /// Color from the second threshold.
    pub threshold2_color: String,
}

impl Default for ChartProperties {
    fn default() -> Self {
        Self {
            min_value: 0,
            max_value: 100,
            auto_value: false,
            width: 400,
            height: 50,
            flip_x: false,
            frame: true,
            frame_color: "#000000".to_owned(),
            background: true,
            background_color: "#FFFFFF".to_owned(),
            color: "#808080".to_owned(),
            threshold: None,
            threshold_color: "#DD8800".to_owned(),
            threshold2: None,
            threshold2_color: "#FF0000".to_owned(),
        }
    }
}

impl ChartProperties {
    pub(crate) const NAMES: &'static [&'static str] = &[
        "MinValue",
        "MaxValue",
        "AutoValue",
        "Width",
        "Height",
        "FlipX",
        "Frame",
        "FrameColor",
        "Background",
        "BackgroundColor",
        "Color",
        "Threshold",
        "ThresholdColor",
        "Threshold2",
        "Threshold2Color",
    ];

    pub(crate) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "MinValue" => Slot::Int(&mut self.min_value),
            "MaxValue" => Slot::Int(&mut self.max_value),
            "AutoValue" => Slot::Bool(&mut self.auto_value),
            "Width" => Slot::Positive(&mut self.width),
            "Height" => Slot::Positive(&mut self.height),
            "FlipX" => Slot::Bool(&mut self.flip_x),
            "Frame" => Slot::Bool(&mut self.frame),
            "FrameColor" => Slot::CheckedColor(&mut self.frame_color),
            "Background" => Slot::Bool(&mut self.background),
            "BackgroundColor" => Slot::CheckedColor(&mut self.background_color),
            "Color" => Slot::CheckedColor(&mut self.color),
            "Threshold" => Slot::Nullable(&mut self.threshold),
            "ThresholdColor" => Slot::CheckedColor(&mut self.threshold_color),
            "Threshold2" => Slot::Nullable(&mut self.threshold2),
            "Threshold2Color" => Slot::CheckedColor(&mut self.threshold2_color),
            _ => return None,
        })
    }

    pub(crate) fn colors_mut(&mut self) -> [&mut String; 5] {
        [
            &mut self.frame_color,
            &mut self.background_color,
            &mut self.color,
            &mut self.threshold_color,
            &mut self.threshold2_color,
        ]
    }
}
