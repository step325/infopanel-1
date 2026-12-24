//! What the host says of each plugin when it has loaded it.

use serde::Deserialize;
use serde_json::Value;

use super::lenient::{null_default, number, optional_number, optional_texts};

/// `PluginMetadataDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct PluginMetadata {
    /// Id of the plugin, part of the sensor ids saved in the profiles.
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    /// Name shown to the user.
    #[serde(deserialize_with = "null_default")]
    pub name: String,
    /// Description shown to the user.
    #[serde(deserialize_with = "null_default")]
    pub description: String,
    /// Settings file that "Open Config File" opens.
    pub config_file_path: Option<String>,
    /// Interval of the plugin's own loop; zero or less when the host drives it.
    #[serde(deserialize_with = "number")]
    pub update_interval_ms: f64,
    /// Buttons of the plugin.
    #[serde(deserialize_with = "null_default")]
    pub actions: Vec<PluginAction>,
    /// Whether it has settings.
    pub is_configurable: bool,
    /// Its settings with their current values.
    #[serde(deserialize_with = "null_default")]
    pub config_properties: Vec<ConfigProperty>,
    /// Images it draws in shared memory.
    #[serde(deserialize_with = "null_default")]
    pub image_descriptors: Vec<ImageDescriptor>,
}

/// `PluginActionDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct PluginAction {
    /// Name to give to `InvokeActionAsync`.
    #[serde(deserialize_with = "null_default")]
    pub method_name: String,
    /// Text of the button.
    #[serde(deserialize_with = "null_default")]
    pub display_name: String,
}

/// `ImageDescriptorDto`. In `OnImageResize` the name holds the id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ImageDescriptor {
    /// Id of the image.
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    /// Name shown in the tree.
    #[serde(deserialize_with = "null_default")]
    pub name: String,
    /// Width in pixels; not to be trusted before checking `buffer_size`.
    pub width: i32,
    /// Height in pixels.
    pub height: i32,
    /// Name of the shared memory.
    #[serde(deserialize_with = "null_default")]
    pub mmf_name: String,
    /// Size of the whole shared memory, header included.
    pub buffer_size: i64,
}

/// The `Type` of a setting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "Option<String>")]
pub enum ConfigType {
    /// A text; also any type this program does not know, as the original app does.
    #[default]
    String,
    /// A whole number of 32 bits.
    Integer,
    /// A number.
    Double,
    /// A switch.
    Boolean,
    /// One of the options.
    Choice,
}

impl From<Option<String>> for ConfigType {
    fn from(text: Option<String>) -> Self {
        match text.as_deref() {
            Some("Integer") => Self::Integer,
            Some("Double") => Self::Double,
            Some("Boolean") => Self::Boolean,
            Some("Choice") => Self::Choice,
            _ => Self::String,
        }
    }
}

/// `PluginConfigPropertyDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ConfigProperty {
    /// Key to give to `ApplyConfigAsync`.
    #[serde(deserialize_with = "null_default")]
    pub key: String,
    /// Label of the setting.
    #[serde(deserialize_with = "null_default")]
    pub display_name: String,
    /// Longer explanation.
    pub description: Option<String>,
    /// What the value is.
    #[serde(rename = "Type")]
    pub kind: ConfigType,
    /// Current value, of any JSON type; a `double` that is not finite arrives as a text.
    pub value: Value,
    /// Lowest number accepted.
    #[serde(deserialize_with = "optional_number")]
    pub min_value: Option<f64>,
    /// Highest number accepted.
    #[serde(deserialize_with = "optional_number")]
    pub max_value: Option<f64>,
    /// Step of the number box.
    #[serde(deserialize_with = "optional_number")]
    pub step: Option<f64>,
    /// Choices of a `Choice`.
    #[serde(deserialize_with = "optional_texts")]
    pub options: Option<Vec<String>>,
}
