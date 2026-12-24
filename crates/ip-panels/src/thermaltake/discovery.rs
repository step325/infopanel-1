//! Which devices are Thermaltake panels, and which of them a saved one is
//! (`ThermaltakePanelHelper.cs`).

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::command::REPORT;
use super::{Claims, MODELS, ThermaltakeModel};
use crate::PanelError;
use crate::claims::Claim;

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// The system as a Thermaltake driver sees it.
pub struct ThermaltakeLinks {
    /// Lists the devices.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
    /// Shared by every Thermaltake driver.
    pub claims: Claims,
}

/// A connected panel, with what the settings file holds of it.
#[derive(Debug)]
pub struct FoundThermaltake {
    /// The listed device.
    pub device: DeviceInfo,
    /// Its model.
    pub model: &'static ThermaltakeModel,
    /// `DeviceId`.
    pub device_id: String,
    /// `DeviceLocation`.
    pub location: String,
}

/// The second and third part of a HID path, `\\?\hid#vid&pid#instance#{guid}`;
/// the whole path if it has no such parts.
#[must_use]
pub fn device_id(path: &str) -> String {
    let mut parts = path.split('#').skip(1);
    match (parts.next(), parts.next()) {
        (Some(kind), Some(instance)) => format!(r"{kind}\{instance}"),
        _ => path.to_owned(),
    }
}

/// The third part of a HID path; empty if it has none.
#[must_use]
pub fn device_location(path: &str) -> String {
    path.split('#').nth(2).unwrap_or_default().to_owned()
}

impl ThermaltakeLinks {
    /// The interfaces of a model that take reports of 1025 bytes with their
    /// number.
    fn listed(&mut self, model: &ThermaltakeModel) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut devices = self.enumerator.devices(TransportKind::Hid, LIST_TIMEOUT)?;
        devices.retain(|device| {
            let long = device.report_lengths.is_some_and(|l| l.output >= REPORT);
            device.kind == TransportKind::Hid && device.usb_id == Some(model.usb) && long
        });
        Ok(devices)
    }

    /// The panel saved as `saved_id`, or the only free one. The C# opens the
    /// first of the vendor and product (`ThermaltakeHidDevice.cs:51-73`).
    pub(super) fn panel(
        &mut self,
        model: &ThermaltakeModel,
        saved_id: &str,
    ) -> Result<(DeviceInfo, Claim), PanelError> {
        let mut found = self.listed(model)?;
        let id = |d: &DeviceInfo| device_id(&d.path);
        let at = self.claims.choose(&found, saved_id, id);
        let device = found.swap_remove(at.ok_or(PanelError::NotFound)?);
        let claim = self.claims.hold(&id(&device)).ok_or(PanelError::NotFound)?;
        Ok((device, claim))
    }
}

/// Every connected panel, for the list shown to the user.
pub fn discover(links: &mut ThermaltakeLinks) -> Result<Vec<FoundThermaltake>, TransportError> {
    let mut found = Vec::new();
    for model in &MODELS {
        let devices = links.listed(model)?;
        found.extend(devices.into_iter().map(|device| FoundThermaltake {
            model,
            device_id: device_id(&device.path),
            location: device_location(&device.path),
            device,
        }));
    }
    Ok(found)
}
