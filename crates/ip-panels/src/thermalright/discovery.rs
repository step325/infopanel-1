//! Which devices are Thermalright panels, and which of them a saved one is.
//!
//! The C# opens the first HID device of the vendor and product
//! (`HidPanelDevice.cs:30-68`): with two panels alike that may be the other one.

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::claims::{Claim, Claims};
use super::{CHIZHU_USB_ID, TROFEO_USB_ID, ThermalrightModel};
use crate::PanelError;

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// A Trofeo interface takes reports of 512 bytes (513 with their number).
const REPORT_LENGTH: usize = 512;

/// The system as a Thermalright driver sees it.
pub struct ThermalrightLinks {
    /// Lists the devices.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
    /// Shared by every Thermalright driver.
    pub claims: Claims,
}

fn is_chizhu(device: &DeviceInfo) -> bool {
    device.kind == TransportKind::Bulk && device.usb_id == Some(CHIZHU_USB_ID)
}

pub(super) fn is_trofeo_hid(device: &DeviceInfo) -> bool {
    device.kind == TransportKind::Hid
        && device.usb_id == Some(TROFEO_USB_ID)
        && device
            .report_lengths
            .is_some_and(|lengths| lengths.output >= REPORT_LENGTH)
}

/// The bulk device of this identifier, else none: identifiers tell two panels
/// apart, and the C# takes no other either.
pub(super) fn chizhu_at(device: &DeviceInfo, saved_id: &str) -> bool {
    is_chizhu(device) && device.instance_id.eq_ignore_ascii_case(saved_id)
}

impl ThermalrightLinks {
    pub(super) fn listed(
        &mut self,
        kind: TransportKind,
        wanted: impl Fn(&DeviceInfo) -> bool,
    ) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut devices = self.enumerator.devices(kind, LIST_TIMEOUT)?;
        devices.retain(wanted);
        Ok(devices)
    }

    /// The ChiZhu panel saved as `saved_id`.
    pub(super) fn chizhu(&mut self, saved_id: &str) -> Result<(DeviceInfo, Claim), PanelError> {
        let found = self.listed(TransportKind::Bulk, |d| chizhu_at(d, saved_id))?;
        let device = found.into_iter().next().ok_or(PanelError::NotFound)?;
        let claim = self.claims.hold(&device.path).ok_or(PanelError::NotFound)?;
        Ok((device, claim))
    }

    /// The HID interface at the saved path. A panel moved to another port has
    /// another path: it is taken if it is the only one that no driver is saved
    /// with and no session holds, and never guessed among two. Also returns how many are connected.
    pub(super) fn trofeo(
        &mut self,
        saved_path: &str,
    ) -> Result<(DeviceInfo, usize, Claim), PanelError> {
        let mut found = self.listed(TransportKind::Hid, is_trofeo_hid)?;
        let connected = found.len();
        let saved = |d: &DeviceInfo| d.path.eq_ignore_ascii_case(saved_path);
        let at = found.iter().position(saved).or_else(|| {
            let free: Vec<usize> = (0..found.len())
                .filter(|&at| !self.claims.is_taken(&found[at].path))
                .collect();
            match free[..] {
                [only] => Some(only),
                _ => None,
            }
        });
        let device = found.swap_remove(at.ok_or(PanelError::NotFound)?);
        let claim = self.claims.hold(&device.path).ok_or(PanelError::NotFound)?;
        Ok((device, connected, claim))
    }
}

/// Every connected panel of the two protocols, for the list shown to the user.
/// A Trofeo starts as the 6.86", as in the C#; the model of a ChiZhu is unknown
/// until it is opened, the probe of the C# (`HLP:295-382`) not being ported.
pub fn discover(
    links: &mut ThermalrightLinks,
) -> Result<Vec<(DeviceInfo, Option<&'static ThermalrightModel>)>, TransportError> {
    let chizhu = links.listed(TransportKind::Bulk, is_chizhu)?;
    let trofeo = links.listed(TransportKind::Hid, is_trofeo_hid)?;
    let first = ThermalrightModel::from_enum_name("TrofeoVision");
    let chizhu = chizhu.into_iter().map(|device| (device, None));
    Ok(chizhu
        .chain(trofeo.into_iter().map(|device| (device, first)))
        .collect())
}
