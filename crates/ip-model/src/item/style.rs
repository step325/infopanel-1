use super::slot::Slot;

/// The properties of `TextDisplayItem`, shared by the items derived from it. Colors are
/// the text of the file, `#RRGGBB` or `#AARRGGBB` when the program wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextStyle {
    /// Font family. The program's default is the first family of the PC, which the data
    /// model cannot know: empty here, to be filled by whoever creates an item.
    pub font: String,
    /// Size in points; more than zero.
    pub font_size: i32,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// Struck through.
    pub strikeout: bool,
    /// Text color.
    pub color: String,
    /// Upper case; the program applies it to clocks and calendars only.
    pub uppercase: bool,
    /// Glow radius, 2 to 20.
    pub glow_radius: i32,
    /// Name of the style of the font.
    pub font_style: String,
    /// Aligned to the right.
    pub right_align: bool,
    /// Centered.
    pub center_align: bool,
    /// Wraps to more lines.
    pub wrap: bool,
    /// Ends cut text with an ellipsis.
    pub ellipsis: bool,
    /// Width of the box, 0 for automatic.
    pub width: i32,
    /// Height of the box, 0 for automatic.
    pub height: i32,
    /// Scrolls long text.
    pub marquee: bool,
    /// Scrolling speed.
    pub marquee_speed: i32,
    /// Gap between repetitions while scrolling.
    pub marquee_spacing: i32,
    /// Draws a glow.
    pub glow_enabled: bool,
    /// Glow color.
    pub glow_color: String,
    /// Name of the `SKBlendMode` of the glow.
    pub glow_blend_mode: String,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font: String::new(),
            font_size: 20,
            bold: false,
            italic: false,
            underline: false,
            strikeout: false,
            color: "#000000".to_owned(),
            uppercase: false,
            glow_radius: 8,
            font_style: String::new(),
            right_align: false,
            center_align: false,
            wrap: true,
            ellipsis: true,
            width: 0,
            height: 0,
            marquee: false,
            marquee_speed: 50,
            marquee_spacing: 40,
            glow_enabled: false,
            glow_color: "#000000".to_owned(),
            glow_blend_mode: "SrcOver".to_owned(),
        }
    }
}

impl TextStyle {
    pub(crate) const NAMES: &'static [&'static str] = &[
        "Font",
        "FontSize",
        "Bold",
        "Italic",
        "Underline",
        "Strikeout",
        "Color",
        "Uppercase",
        "GlowRadius",
        "FontStyle",
        "RightAlign",
        "CenterAlign",
        "Wrap",
        "Ellipsis",
        "Width",
        "Height",
        "Marquee",
        "MarqueeSpeed",
        "MarqueeSpacing",
        "GlowEnabled",
        "GlowColor",
        "GlowBlendMode",
    ];

    pub(crate) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Font" => Slot::Text(&mut self.font),
            "FontSize" => Slot::FontSize(&mut self.font_size),
            "Bold" => Slot::Bool(&mut self.bold),
            "Italic" => Slot::Bool(&mut self.italic),
            "Underline" => Slot::Bool(&mut self.underline),
            "Strikeout" => Slot::Bool(&mut self.strikeout),
            "Color" => Slot::Text(&mut self.color),
            "Uppercase" => Slot::Bool(&mut self.uppercase),
            "GlowRadius" => Slot::GlowRadius(&mut self.glow_radius),
            "FontStyle" => Slot::Text(&mut self.font_style),
            "RightAlign" => Slot::Bool(&mut self.right_align),
            "CenterAlign" => Slot::Bool(&mut self.center_align),
            "Wrap" => Slot::Bool(&mut self.wrap),
            "Ellipsis" => Slot::Bool(&mut self.ellipsis),
            "Width" => Slot::Int(&mut self.width),
            "Height" => Slot::Int(&mut self.height),
            "Marquee" => Slot::Bool(&mut self.marquee),
            "MarqueeSpeed" => Slot::Int(&mut self.marquee_speed),
            "MarqueeSpacing" => Slot::Int(&mut self.marquee_spacing),
            "GlowEnabled" => Slot::Bool(&mut self.glow_enabled),
            "GlowColor" => Slot::Text(&mut self.glow_color),
            "GlowBlendMode" => Slot::Text(&mut self.glow_blend_mode),
            _ => return None,
        })
    }
}
