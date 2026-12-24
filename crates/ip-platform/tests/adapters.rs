//! The addresses the web server can be told to listen on
//! (`SettingsPage.xaml.cs:31-52`). The list of the adapters is the system's; which of
//! them count is a rule, tried here.

#![allow(clippy::unwrap_used)]

use std::net::Ipv4Addr;

use ip_platform::{Adapter, adapter_addresses_of};

const ETHERNET: u32 = 6;
const LOOPBACK: u32 = 24;
const WIRELESS: u32 = 71;
const TUNNEL: u32 = 131;

#[test]
fn only_ethernet_and_wifi_give_addresses_and_never_a_self_given_one() {
    let adapter = |kind, address: [u8; 4]| Adapter {
        kind,
        address: Ipv4Addr::from(address),
    };
    let found = [
        adapter(LOOPBACK, [127, 0, 0, 1]),
        adapter(ETHERNET, [192, 168, 1, 5]),
        adapter(TUNNEL, [10, 8, 0, 2]),
        adapter(WIRELESS, [169, 254, 3, 4]),
        adapter(WIRELESS, [10, 0, 0, 7]),
    ];
    let expected = [Ipv4Addr::new(192, 168, 1, 5), Ipv4Addr::new(10, 0, 0, 7)];
    assert_eq!(adapter_addresses_of(found), expected);
}

/// What the computer has is not known: the call answers.
#[cfg(windows)]
#[test]
fn the_system_lists_its_adapters() {
    for address in ip_platform::adapter_addresses() {
        assert!(
            !address.is_loopback() && !address.is_link_local(),
            "{address}"
        );
    }
}
