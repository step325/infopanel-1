//! Which listed interface is of the same device as another one. A vendor and a
//! product do not tell two panels alike apart.

use ip_transport::DeviceInfo;

type Field = fn(&DeviceInfo) -> Option<&str>;

/// An empty field says no more than a missing one.
fn known(field: &Option<String>) -> Option<&str> {
    field.as_deref().filter(|value| !value.is_empty())
}

/// The physical position, if the system says one.
pub(crate) fn location(device: &DeviceInfo) -> Option<&str> {
    known(&device.location)
}

/// The serial number, if the device has one.
pub(crate) fn serial(device: &DeviceInfo) -> Option<&str> {
    known(&device.serial_number)
}

/// The one of `among` with the field of `of`, if only one has it.
fn only(of: &DeviceInfo, among: &[DeviceInfo], field: Field) -> Option<usize> {
    let wanted = field(of)?;
    let mut same = (0..among.len()).filter(|&at| field(&among[at]) == Some(wanted));
    let first = same.next()?;
    same.next().is_none().then_some(first)
}

/// The only one at the place of `of`.
pub(crate) fn at_place(of: &DeviceInfo, among: &[DeviceInfo]) -> Option<usize> {
    only(of, among, location)
}

/// The only one with the serial number of `of`, which some makers give to every
/// unit.
pub(crate) fn of_serial(of: &DeviceInfo, among: &[DeviceInfo]) -> Option<usize> {
    only(of, among, serial)
}
