//! The five notifications of `IPluginClientCallback`.

use std::collections::BTreeMap;

use crate::{Container, ImageDescriptor, Performance, PluginMetadata, Result, SensorBatch};

/// What the host tells the app without being asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Notification {
    /// `OnPluginsLoaded`: sent once, before the answer to `InitializeAsync`.
    PluginsLoaded {
        /// The plugins, in the order of the DLL.
        plugins: Vec<PluginMetadata>,
        /// Their containers, by plugin id.
        containers: BTreeMap<String, Vec<Container>>,
    },
    /// `OnSensorUpdate`: the entries that changed.
    SensorUpdate(Vec<SensorBatch>),
    /// `OnPluginError`: a plugin failed to start, or an action or a setting failed.
    PluginError {
        /// The plugin.
        plugin_id: String,
        /// Text of the exception.
        message: String,
    },
    /// `OnPerformanceUpdate`: every two seconds.
    Performance(Vec<Performance>),
    /// `OnImageResize`: an image moved to a new shared memory.
    ImageResize {
        /// The plugin.
        plugin_id: String,
        /// The new memory.
        image: ImageDescriptor,
    },
}

impl Notification {
    /// Reads the arguments of `method`; `None` when the method is not a notification.
    pub(crate) fn decode(method: &str, params: &str) -> Option<Result<Self>> {
        let decode: fn(&str) -> Result<Self> = match method {
            "OnPluginsLoaded" => plugins_loaded,
            "OnSensorUpdate" => sensor_update,
            "OnPluginError" => plugin_error,
            "OnPerformanceUpdate" => performance,
            "OnImageResize" => image_resize,
            _ => return None,
        };
        Some(decode(params))
    }
}

fn plugins_loaded(params: &str) -> Result<Notification> {
    let (plugins, containers) = serde_json::from_str(params)?;
    Ok(Notification::PluginsLoaded {
        plugins,
        containers,
    })
}

fn sensor_update(params: &str) -> Result<Notification> {
    let (batches,) = serde_json::from_str(params)?;
    Ok(Notification::SensorUpdate(batches))
}

fn plugin_error(params: &str) -> Result<Notification> {
    let (plugin_id, message) = serde_json::from_str(params)?;
    Ok(Notification::PluginError { plugin_id, message })
}

fn performance(params: &str) -> Result<Notification> {
    let (performances,) = serde_json::from_str(params)?;
    Ok(Notification::Performance(performances))
}

fn image_resize(params: &str) -> Result<Notification> {
    let (plugin_id, image) = serde_json::from_str(params)?;
    Ok(Notification::ImageResize { plugin_id, image })
}
