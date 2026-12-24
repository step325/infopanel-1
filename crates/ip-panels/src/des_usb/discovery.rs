//! Search of the connected screens, for the list shown to the user.

use ip_transport::{DeviceEnumerator, DeviceInfo, Timeout, TransportError, TransportKind};

use super::DesUsbModel;

pub(super) const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// The listed devices that are one of `models`. Unlike the C# search of Lian Li
/// screens, a device without a location is kept, as the Linux port does.
pub(crate) fn discover(
    enumerator: &mut dyn DeviceEnumerator,
    models: &'static [DesUsbModel],
) -> Result<Vec<(DeviceInfo, &'static DesUsbModel)>, TransportError> {
    let devices = enumerator.devices(TransportKind::Bulk, LIST_TIMEOUT)?;
    let found = devices.into_iter().filter_map(|device| {
        let model = models.iter().find(|model| model.is(&device))?;
        Some((device, model))
    });
    Ok(found.collect())
}
