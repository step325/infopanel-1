//! What can go wrong when the program asks something of a plugin host.

use std::io;

/// A request to the manager that could not be carried out.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    /// No plugin folder is known by this name.
    #[error("no plugin host is registered as {0}")]
    UnknownHost(String),
    /// The host is off, starting or failed.
    #[error("the plugin host {0} is not running")]
    NotRunning(String),
    /// No running plugin has this action.
    #[error("no loaded plugin {plugin_id} has the action {method}")]
    NoAction {
        /// The plugin asked for.
        plugin_id: String,
        /// The method asked for.
        method: String,
    },
    /// The host answered with no settings at all.
    #[error("the plugin {0} is unknown or has no settings")]
    NotConfigurable(String),
    /// The thread that watches a host could not be started.
    #[error("cannot start the thread of a plugin host: {0}")]
    Thread(#[from] io::Error),
    /// The call itself failed.
    #[error(transparent)]
    Call(#[from] crate::Error),
}
