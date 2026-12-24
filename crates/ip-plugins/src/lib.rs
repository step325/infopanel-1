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
//! The files are here too: which plugins there are ([`discover_plugins`]), which are off
//! ([`DisabledPlugins`]), installing them from ZIP ([`install_zip`]) and the [`Catalog`].
//! The folders are given by the caller.
//!
//! Only the `cfg(windows)` modules of the launcher and of the images call the system, with
//! `unsafe`.

mod bridge;
mod catalog;
mod client;
mod config_value;
mod discovery;
mod dispatcher;
mod dto;
mod error;
pub mod fake;
pub mod framing;
mod host;
mod image;
mod info;
mod install;
mod message;
mod notification;
mod pending;
mod state;

pub use bridge::{PluginSensors, SensorBridge, SensorContainer, SensorEntry};
pub use catalog::{
    Asset, Catalog, CatalogError, Category, DotNetVersion, Download, Fetch, FetchError, HttpFetch,
    REGISTRY_URL, Registry, RegistryEntry, Release, Response, Status, installed_package, is_update,
    latest_release, parse_releases, status_of,
};
pub use client::{Client, connect};
pub use config_value::ConfigValue;
pub use discovery::{
    BUNDLED_FOLDER, BUNDLED_PLUGINS, Discovery, Origin, PluginFolders, PluginPackage, Problem,
    discover_plugins, write_hub,
};
pub use dispatcher::Dispatcher;
pub use dto::{
    ConfigProperty, ConfigType, Container, Entry, EntryUpdate, ImageDescriptor, Kind, Performance,
    PluginAction, PluginMetadata, SensorBatch, SensorValue, TableCell, TableValue,
};
pub use error::{Error, Result};
#[cfg(windows)]
pub use host::windows::WindowsLauncher;
pub use host::{
    Ending, HOST_DATA_VARIABLE, HOST_FILE_NAME, HostError, HostEvent, HostLauncher, HostManager,
    HostProcess, HostProgram, HostSpec, HostState, HostUsage, Launched, RestartPolicy, Restarts,
    Timings, host_settings_folder, pipe_name,
};
#[cfg(windows)]
pub use image::windows::WindowsImageOpener;
pub use image::{
    ImageError, ImageFailure, ImageMemory, ImageOpener, ImageReader, PluginImages, RgbaImage,
    plugin_image_uri,
};
pub use info::PluginInfo;
pub use install::{
    ArchivePlan, HOST_RUNTIME, InstallError, Installed, Limits, OpenedArchive, inspect_archive,
    install_archive, install_pending_zips, install_zip, recover_installs, uninstall_plugin,
};
pub use ip_sensors::libre::DOTNET_FOLDER;
pub use notification::Notification;
pub use pending::Pending;
pub use state::DisabledPlugins;
