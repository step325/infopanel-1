//! The protocol between InfoPanel and the .NET plugin host: JSON-RPC 2.0 over a byte pipe,
//! as StreamJsonRpc 2.24 writes it with its default options.
//!
//! [`connect`] takes the two directions of any stream. The [`Client`] sends the five methods
//! of the host; the [`Dispatcher`] reads, hands each answer to its caller and returns the
//! five notifications. Opening the pipe and running the host are not part of this crate yet.

mod client;
mod config_value;
mod dispatcher;
mod dto;
mod error;
pub mod framing;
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
pub use notification::Notification;
pub use pending::Pending;
