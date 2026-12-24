//! Reading and writing `settings.xml`, which .NET saves without byte order mark.

use super::Settings;
use crate::ModelError;
use crate::document::{read_root, write_root};
use crate::item::properties;
use crate::xml::XmlContent;

const ROOT: &str = "Settings";

/// Reads `settings.xml`. An error means the file cannot be used, as the program would
/// refuse it too: it must be left alone, and the backup tried.
pub fn read_settings(bytes: &[u8]) -> Result<Settings, ModelError> {
    let (root, format) = read_root(bytes, ROOT)?;
    let mut settings: Settings = properties::read(&root)?;
    settings.format = format;
    Ok(settings)
}

/// Writes `settings.xml` as `XmlSerializer` does.
pub fn write_settings(settings: &Settings) -> Vec<u8> {
    let children = XmlContent::Elements(properties::write(settings));
    write_root(ROOT, children, &settings.format)
}
