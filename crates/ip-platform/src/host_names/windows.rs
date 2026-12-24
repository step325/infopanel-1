//! `GetComputerNameExW`: the DNS host name and the full name in the domain.

use windows_sys::Win32::System::SystemInformation::{
    COMPUTER_NAME_FORMAT, ComputerNameDnsFullyQualified, ComputerNameDnsHostname,
    GetComputerNameExW,
};

/// The longest name of the domain name system, and its closing zero.
const LENGTH: u32 = 256;

fn name(kind: COMPUTER_NAME_FORMAT) -> Option<String> {
    let mut written = [0_u16; LENGTH as usize];
    let mut length = LENGTH;
    // SAFETY: a buffer as long as `length` says.
    let read = unsafe { GetComputerNameExW(kind, written.as_mut_ptr(), &mut length) };
    let length = usize::try_from(length).ok()?;
    (read != 0).then(|| String::from_utf16_lossy(&written[..length.min(written.len())]))
}

pub(super) fn host_names() -> Vec<String> {
    let kinds = [ComputerNameDnsHostname, ComputerNameDnsFullyQualified];
    kinds.into_iter().filter_map(name).collect()
}
