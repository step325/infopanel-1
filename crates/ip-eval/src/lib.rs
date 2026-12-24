//! What a sensor item has to draw: from an element of a profile and the readings of the
//! sensors to text, color and numbers, with the rules of the C# program. Nothing here
//! draws: no fonts, no Skia, no clock and no system locale, which all come from outside.
//!
//! - text: [`text_content`], [`sensor_text`], [`sensor_color`], [`table_content`];
//! - charts: [`graph_values`], [`bar_value`], [`donut_value`], [`gauge_frame`];
//! - images: [`sensor_image_visible`], [`http_image_address`].
//!
//! The expected values of the tests are printed by `tools/oracle/eval`, which compiles
//! the original C# files.

mod bar;
mod chart;
mod color;
mod content;
mod gauge;
mod graph;
mod images;
mod locale;
mod motion;
mod reading;
mod scale;
mod sensor_text;
mod table;
mod thousands;

pub use bar::{BarValue, bar_value, donut_value};
pub use chart::{ChartFrame, Level};
pub use color::sensor_color;
pub use content::{TextContent, TextContext, text_content};
pub use gauge::{GaugeFrame, GaugeState, gauge_frame};
pub use graph::{GraphPoint, GraphValues, graph_values};
pub use images::{http_image_address, sensor_image_visible};
pub use locale::Locale;
pub use motion::ChartMotion;
pub use reading::sensor_id;
pub use sensor_text::sensor_text;
pub use table::{TableColumn, TableContent, table_content};
