//! The protocol between InfoPanel and the .NET plugin host: JSON-RPC 2.0 over a byte pipe,
//! as StreamJsonRpc 2.24 writes it with its default options.
//!
//! [`connect`] takes the two directions of any stream. The [`Client`] sends the five methods
//! of the host; the [`Dispatcher`] reads, hands each answer to its caller and returns the
//! five notifications. [`HostManager`] creates the pipes, runs the hosts and watches them.
//!
//! Only the `cfg(windows)` module of the launcher calls the system, with `unsafe`.

mod client;
mod config_value;
mod dispatcher;
mod dto;
mod error;
pub mod fake;
pub mod framing;
mod host;
mod message;
mod notification;
mod pending;

pub use client::{Client, connect};
pub use config_value::ConfigValue;
pub use dispatcher::Dispatcher;
pub use dto::{
    ConfigProperty, ConfigType, Container, Entry, EntryUpdate, ImageDescriptor, Kind, Performance,
    PluginAction, PluginMetadata, SensorBatch, SensorValue, TableCell, TableValue,
};
pub use error::{Error, Result};
#[cfg(windows)]
pub use host::windows::WindowsLauncher;
pub use host::{
    Ending, HostError, HostEvent, HostLauncher, HostManager, HostProcess, HostProgram, HostSpec,
    HostState, HostUsage, Launched, RestartPolicy, Restarts, Timings, pipe_name,
};
pub use notification::Notification;
pub use pending::Pending;
