//! Which listed interface is of the same device as another one. A vendor and a
//! product do not tell two panels alike apart.

use ip_transport::DeviceInfo;

type Field = fn(&DeviceInfo) -> Option<&str>;

/// The one of `among` with the field of `of`, if only one has it.
fn only(of: &DeviceInfo, among: &[DeviceInfo], field: Field) -> Option<usize> {
    let wanted = field(of).filter(|value| !value.is_empty())?;
    let mut same = (0..among.len()).filter(|&at| field(&among[at]) == Some(wanted));
    let first = same.next()?;
    same.next().is_none().then_some(first)
}

/// The only one at the place of `of`.
pub(crate) fn at_place(of: &DeviceInfo, among: &[DeviceInfo]) -> Option<usize> {
    only(of, among, |device| device.location.as_deref())
}

/// The only one with the serial number of `of`, which some makers give to every
/// unit.
pub(crate) fn of_serial(of: &DeviceInfo, among: &[DeviceInfo]) -> Option<usize> {
    only(of, among, |device| device.serial_number.as_deref())
}
