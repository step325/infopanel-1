//! The five methods of `IPluginHostService`.

use std::io::{BufReader, Read, Write};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::pending::{Calls, lock};
use crate::{ConfigProperty, ConfigValue, Dispatcher, Error, Pending, PluginMetadata, Result};
use crate::{framing, message};

/// The writing side, used by the client and by the dispatcher's replies.
pub(crate) struct Link<W> {
    writer: Mutex<W>,
    pub(crate) calls: Calls,
    /// A write has failed, maybe with half a message out.
    broken: AtomicBool,
}

impl<W: Write> Link<W> {
    /// Writes one whole message. After a failure nothing else is written, because it would
    /// follow a fragment, and every call fails.
    pub(crate) fn send(&self, body: &[u8]) -> Result<()> {
        let mut writer = lock(&self.writer);
        if self.broken.load(Ordering::SeqCst) {
            return Err(Error::Closed);
        }
        framing::write_frame(&mut *writer, body).inspect_err(|_| {
            self.broken.store(true, Ordering::SeqCst);
            self.calls.close();
        })
    }
}

/// Splits a stream into the side that calls and the side that reads. The dispatcher must be
/// kept reading, on its own thread: the host does not slow down for a slow reader.
pub fn connect<R: Read, W: Write>(reader: R, writer: W) -> (Client<W>, Dispatcher<R, W>) {
    let link = Arc::new(Link {
        writer: Mutex::new(writer),
        calls: Calls::default(),
        broken: AtomicBool::new(false),
    });
    let client = Client { link: link.clone() };
    (client, Dispatcher::new(BufReader::new(reader), link))
}

/// Calls the plugin host. Cheap to clone and usable from several threads.
pub struct Client<W> {
    link: Arc<Link<W>>,
}

impl<W> Clone for Client<W> {
    fn clone(&self) -> Self {
        let link = self.link.clone();
        Self { link }
    }
}

impl<W: Write> Client<W> {
    /// Whether a write has failed: the host has to be replaced.
    pub(crate) fn is_broken(&self) -> bool {
        self.link.broken.load(Ordering::SeqCst)
    }

    /// Whether both talk over the same connection.
    pub(crate) fn is_same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.link, &other.link)
    }

    /// `InitializeAsync`: loads the plugins. Not to be called twice on one host.
    pub fn initialize(&self) -> Result<Pending<Vec<PluginMetadata>>> {
        let no_arguments: [(); 0] = [];
        self.call("InitializeAsync", no_arguments, None)
    }

    /// `InvokeActionAsync`. A failure of the action arrives as `OnPluginError`.
    pub fn invoke_action(&self, plugin_id: &str, method_name: &str) -> Result<Pending<()>> {
        self.call("InvokeActionAsync", (plugin_id, method_name), None)
    }

    /// `GetConfigPropertiesAsync`: empty when the plugin is unknown or has no settings.
    pub fn config_properties(&self, plugin_id: &str) -> Result<Pending<Vec<ConfigProperty>>> {
        self.call("GetConfigPropertiesAsync", (plugin_id,), None)
    }

    /// `ApplyConfigAsync`: answers with all the settings, because one can change others.
    pub fn apply_config(
        &self,
        plugin_id: &str,
        key: &str,
        value: &ConfigValue,
    ) -> Result<Pending<Vec<ConfigProperty>>> {
        self.call("ApplyConfigAsync", (plugin_id, key, value), None)
    }

    /// `ShutdownAsync`. The separate host program closes the pipe instead of answering, so
    /// a closed pipe counts as done; the caller then waits for the process to exit.
    pub fn shutdown(&self) -> Result<Pending<()>> {
        let no_arguments: [(); 0] = [];
        self.call("ShutdownAsync", no_arguments, Some("null"))
    }

    fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: impl Serialize,
        if_closed: Option<&'static str>,
    ) -> Result<Pending<T>> {
        let calls = self.link.calls.clone();
        let (id, receiver) = calls.register()?;
        let sent = message::request(id, method, params).and_then(|body| self.link.send(&body));
        if let Err(error) = sent {
            calls.forget(id);
            return Err(error);
        }
        Ok(Pending {
            id,
            calls,
            receiver,
            if_closed,
            result: PhantomData,
        })
    }
}
