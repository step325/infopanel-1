//! The logic of the plugins page, without the window.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use ip_dotnet::{Culture, NumberFormat, format_number};
use ip_plugins::{ConfigProperty, ConfigType, InstallError, Limits, inspect_archive};
use serde_json::Value;

use crate::number::Rule;

/// Checks an archive the user chose, so that a wrong one is told at once.
pub(crate) fn check_archive(path: &Path) -> Result<(), InstallError> {
    let stem = path.file_stem().and_then(|stem| stem.to_str());
    let file = BufReader::new(File::open(path)?);
    inspect_archive(file, stem, Limits::default())?;
    Ok(())
}

/// Whether the address of a manifest is one a browser opens. Anything else could name a
/// program to start.
pub(crate) fn is_web_address(address: &str) -> bool {
    let start = |scheme: &str| {
        address
            .get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    start("https://") || start("http://")
}

/// `FormatMemory` (`PluginsViewModel.cs:583-590`).
pub(crate) fn memory(bytes: u64, numbers: &Culture) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = MB * 1024.0;
    let bytes = bytes as f64;
    let (amount, unit) = if bytes >= GB {
        (bytes / GB, "GB")
    } else {
        (bytes / MB, "MB")
    };
    let text = format_number(amount, &NumberFormat::Fixed(Some(1)), numbers);
    format!("{text} {unit}")
}

/// The number of a setting; one that is not there, `NaN`.
pub(crate) fn number_of(value: &Value) -> f64 {
    let written = || value.as_str().and_then(|text| text.parse().ok());
    value.as_f64().or_else(written).unwrap_or(f64::NAN)
}

/// The field of a number (`PluginProperties.xaml:40-83`): its limits, its step and its
/// decimals. Limits the wrong way round leave the upper one, as `ConfigProperty::number`.
pub(crate) fn rule(property: &ConfigProperty) -> Rule {
    let whole = property.kind == ConfigType::Integer;
    let declared = |limit: Option<f64>| limit.filter(|limit| !limit.is_nan());
    let (least, most) = if whole {
        (f64::from(i32::MIN), f64::from(i32::MAX))
    } else {
        (f64::MIN, f64::MAX)
    };
    let mut low = declared(property.min_value).unwrap_or(least);
    let mut high = declared(property.max_value).unwrap_or(most);
    if whole {
        (low, high) = (low.ceil(), high.floor());
    }
    let step = declared(property.step).unwrap_or(if whole { 1.0 } else { 0.1 });
    Rule::new(low.min(high), high)
        .step(step)
        .decimals(if whole { 0 } else { 2 })
}

#[cfg(test)]
mod tests;
