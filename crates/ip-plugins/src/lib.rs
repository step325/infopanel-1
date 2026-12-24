//! The protocol between InfoPanel and the .NET plugin host: JSON-RPC 2.0 over a byte pipe,
//! as StreamJsonRpc 2.24 writes it with its default options.
//!
//! [`connect`] takes the two directions of any stream. The [`Client`] sends the five methods
//! of the host; the [`Dispatcher`] reads, hands each answer to its caller and returns the
//! five notifications. [`HostManager`] creates the pipes, runs the hosts and watches them.
//!
//! What the hosts tell goes to the sensor store through [`SensorBridge`], and the images
//! they draw, which live in shared memory, are read through [`PluginImages`].
//!
//! Only the `cfg(windows)` modules of the launcher and of the images call the system, with
//! `unsafe`.

mod bridge;
mod client;
mod config_value;
mod dispatcher;
mod dto;
mod error;
pub mod fake;
pub mod framing;
mod host;
mod image;
mod message;
mod notification;
mod pending;

pub use bridge::SensorBridge;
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
#[cfg(windows)]
pub use image::windows::WindowsImageOpener;
pub use image::{
    ImageError, ImageFailure, ImageMemory, ImageOpener, ImageReader, PluginImages, RgbaImage,
    plugin_image_uri,
};
pub use notification::Notification;
pub use pending::Pending;
