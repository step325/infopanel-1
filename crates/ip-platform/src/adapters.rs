//! The IPv4 addresses of the Ethernet and Wi-Fi adapters, which the web server can be
//! told to listen on (`SettingsPage.xaml.cs:31-52`).

use std::net::Ipv4Addr;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// `IF_TYPE_ETHERNET_CSMACD` and `IF_TYPE_IEEE80211`.
const COUNTED: [u32; 2] = [6, 71];

/// One address of one adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adapter {
    /// The type of the interface (`IfType`).
    pub kind: u32,
    /// An address it has.
    pub address: Ipv4Addr,
}

/// The addresses to offer: those of Ethernet and Wi-Fi, without the ones a system gives
/// itself (`169.254.x.x`).
pub fn adapter_addresses_of(found: impl IntoIterator<Item = Adapter>) -> Vec<Ipv4Addr> {
    let counted = found
        .into_iter()
        .filter(|adapter| COUNTED.contains(&adapter.kind));
    counted
        .map(|adapter| adapter.address)
        .filter(|address| !address.is_link_local())
        .collect()
}

/// The addresses of this computer; empty when they cannot be listed, and always
/// elsewhere than on Windows.
pub fn adapter_addresses() -> Vec<Ipv4Addr> {
    #[cfg(windows)]
    {
        adapter_addresses_of(windows::list())
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
