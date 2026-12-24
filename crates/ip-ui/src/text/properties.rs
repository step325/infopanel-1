//! The property panels.

use ip_model::SensorType;

pub(crate) const CLOSE: &str = "Close Properties";
pub(crate) const NOTHING: &str = "Select an item in the list or on the canvas to change \
    its properties. The left button selects and drags; Ctrl or Shift add to the \
    selection; the arrows move and Delete removes.";
pub(crate) const UNKNOWN_KIND: &str = "This version does not know this kind of item; it \
    is kept as it is.";

pub(crate) const MOVE_LEFT: &str = "Move Left";
pub(crate) const MOVE_RIGHT: &str = "Move Right";
pub(crate) const MOVE_UP: &str = "Move Up";
pub(crate) const MOVE_DOWN: &str = "Move Down";
pub(crate) const LOCKED_STAY: &str = "Locked items do not move.";
pub(crate) const POSITION_X: &str = "Position X";
pub(crate) const POSITION_Y: &str = "Position Y";

pub(crate) const TEXT: &str = "Text";
pub(crate) const UNDERLINE: &str = "Underline";
pub(crate) const STRIKEOUT: &str = "Strikethrough";
pub(crate) const RIGHT_ALIGN: &str = "Right align";
pub(crate) const UPPERCASE: &str = "Uppercase";
pub(crate) const WRAP: &str = "Wrap Text";
pub(crate) const ELLIPSIS: &str = "Ellipsis";
pub(crate) const CENTER_ALIGN: &str = "Center align";
pub(crate) const MARQUEE: &str = "Marquee";
pub(crate) const GLOW: &str = "Glow effect";
pub(crate) const NEEDS_WIDTH: &str = "Fixed width required";
pub(crate) const FONT: &str = "Font Family";
pub(crate) const FONT_STYLE: &str = "Font Style";
pub(crate) const FIXED_WIDTH: &str = "Fixed Width";
pub(crate) const MARQUEE_SPACING: &str = "Marquee spacing";
pub(crate) const MARQUEE_SPEED: &str = "Marquee speed";
pub(crate) const COLOR: &str = "Font Color";
pub(crate) const SIZE: &str = "Font Size";
pub(crate) const GLOW_COLOR: &str = "Glow color";
pub(crate) const GLOW_BLEND: &str = "Glow blend";
pub(crate) const GLOW_RADIUS: &str = "Glow radius";
pub(crate) const ROTATION: &str = "Rotation °";

pub(crate) const GLOW_TITLE: &str = "Glow effect";
pub(crate) const GLOW_WARNING: &str = "Using many glow effects in a panel may impact \
    performance.";
pub(crate) const GLOW_SILENCE: &str = "Don't remind me again during this session";
pub(crate) const GLOW_TIPS: &str = "Radius: 4-8 gives a tight halo; 10-14 a softer \
    spread. On dark backgrounds try Screen or Plus blend; on light ones a darker glow \
    color or SrcOver.";

pub(crate) const SENSOR: &str = "Sensor";
pub(crate) const ABSOLUTE: &str = "Absolute";
pub(crate) const SHOW_NAME: &str = "Show Name";
pub(crate) const SHOW_UNIT: &str = "Show Unit";
pub(crate) const THOUSANDS: &str = "Thousands Separator";
pub(crate) const AUTO_SCALE: &str = "Auto-scale value and unit";
pub(crate) const UNIT_SPACE: &str = "Separate unit from value with a space";
pub(crate) const READING: &str = "Reading";
pub(crate) const MULTIPLIER: &str = "Multiplier (toggle for divisor)";
pub(crate) const DIVISOR: &str = "Divisor (toggle for multiplier)";
pub(crate) const DIVIDE: &str = "Divide";
pub(crate) const MODIFIER: &str = "Modifier";
pub(crate) const MODIFIER_HINT: &str = "Useful for inversing values. E.g. -32000 (with \
    ABS) from Memory Usage for Memory Free.";
pub(crate) const OVERRIDE_PRECISION: &str = "Override Precision";
pub(crate) const PRECISION: &str = "Precision";
pub(crate) const OVERRIDE_UNIT: &str = "Override Unit";
pub(crate) const UNIT: &str = "Unit";
pub(crate) const THRESHOLD_1: &str = "≥ Threshold #1";
pub(crate) const THRESHOLD_1_COLOR: &str = "Threshold #1 Color";
pub(crate) const THRESHOLD_2: &str = "≥ Threshold #2";
pub(crate) const THRESHOLD_2_COLOR: &str = "Threshold #2 Color";

pub(crate) const TABLE_SENSOR: &str = "Table Sensor";
pub(crate) const SHOW_HEADERS: &str = "Show headers";
pub(crate) const MAX_ROWS: &str = "Max Rows";
pub(crate) const TABLE_FORMAT: &str = "Table Format (Press tab to apply)";
pub(crate) const FORMAT_DETAILS: &str = "Format details:\nSeparator => |\n\
    Column Settings => [Column Number]:[Pixel Width]\n\nExample:\n\
    0:200|1:60|2:60 => Columns ordered by 0,1,2 with 200px, 60px and 60px width.\n\
    1:100|0:60|2:60 => Columns ordered by 1,0,2 with 100px, 60px and 60px width.\n\
    Invalid formats will be ignored on per column basis.";

/// Where a sensor comes from (`SensorSourceConverter.cs`); `remote` is the computer of
/// a remote HWiNFO, -1 for this one.
pub(crate) fn sensor_source(kind: &SensorType, remote: i32) -> String {
    let name = match kind {
        SensorType::HwInfo if remote >= 0 => return format!("HWiNFO Remote Sensor {remote}"),
        SensorType::HwInfo => "HWiNFO Sensor",
        SensorType::Libre => "Libre Sensor",
        SensorType::Plugin => "Plugin Sensor",
        SensorType::Hwmon | SensorType::Unknown(_) => "Sensor",
    };
    name.to_owned()
}

pub(crate) const FORMAT: &str = "Custom Format";
pub(crate) const TEMPLATES: &str = "Quick Templates";
pub(crate) const CUSTOM: &str = "Custom...";
pub(crate) const PREVIEW: &str = "Preview:";
pub(crate) const INVALID_FORMAT: &str = "Invalid format";
pub(crate) const BUILDER: &str = "Format Builder (mouse over for details)";
pub(crate) const SPACE: &str = "Space";

/// The ready formats of a clock (`DateTimeProperties.xaml.cs:92-99`).
pub(crate) const CLOCK_TEMPLATES: [(&str, &str); 5] = [
    ("Time 12-hour (3:45 PM)", "h:mm tt"),
    ("Time 12-hour with seconds (3:45:30 PM)", "h:mm:ss tt"),
    ("Time 24-hour (15:45)", "HH:mm"),
    ("Time 24-hour with seconds (15:45:30)", "HH:mm:ss"),
    ("Hour only (3 PM)", "h tt"),
];

/// Those of a calendar (`:101-109`).
pub(crate) const CALENDAR_TEMPLATES: [(&str, &str); 6] = [
    ("Short Date (12/25/24)", "M/d/yy"),
    ("Medium Date (Dec 25, 2024)", "MMM d, yyyy"),
    ("Long Date (December 25, 2024)", "MMMM d, yyyy"),
    (
        "Full Date (Monday, December 25, 2024)",
        "dddd, MMMM d, yyyy",
    ),
    ("ISO Date (2024-12-25)", "yyyy-MM-dd"),
    ("European (25/12/2024)", "dd/MM/yyyy"),
];

/// What the buttons of a clock insert, with the hint of each.
pub(crate) const TIME_PARTS: [(&str, &str); 10] = [
    ("h", "Hour 12 (1-12)"),
    ("hh", "Hour 12 (01-12)"),
    ("H", "Hour 24 (0-23)"),
    ("HH", "Hour 24 (00-23)"),
    ("m", "Minute (0-59)"),
    ("mm", "Minute (00-59)"),
    ("s", "Second (0-59)"),
    ("ss", "Second (00-59)"),
    ("tt", "AM/PM"),
    ("t", "A/P"),
];

/// Those of a calendar.
pub(crate) const DATE_PARTS: [(&str, &str); 10] = [
    ("d", "Day (1-31)"),
    ("dd", "Day (01-31)"),
    ("ddd", "Day name (Mon)"),
    ("dddd", "Day name (Monday)"),
    ("M", "Month (1-12)"),
    ("MM", "Month (01-12)"),
    ("MMM", "Month name (Dec)"),
    ("MMMM", "Month name (December)"),
    ("yy", "Year (24)"),
    ("yyyy", "Year (2024)"),
];

/// The separators of both: label, inserted text, hint.
pub(crate) const SEPARATORS: [(&str, &str, &str); 5] = [
    ("/", "/", "Slash separator"),
    ("-", "-", "Dash separator"),
    (":", ":", "Colon separator"),
    (SPACE, " ", "Space separator"),
    (",", ", ", "Comma separator"),
];
