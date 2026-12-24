//! `GetAdaptersAddresses`, asked for IPv4 alone.

use std::net::Ipv4Addr;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses,
    IP_ADAPTER_ADDRESSES_LH, IP_ADAPTER_UNICAST_ADDRESS_LH,
};
use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

use super::Adapter;

/// The size Microsoft suggests to start with.
const FIRST_SIZE: u32 = 15 * 1024;
/// The list can grow between the question and the answer.
const TRIES: usize = 4;

/// Each address of each adapter, nothing if the system refuses.
pub(super) fn list() -> Vec<Adapter> {
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size = FIRST_SIZE;
    for _ in 0..TRIES {
        // Of 8 byte units, so that the structures are aligned.
        let mut buffer = vec![0_u64; (size as usize).div_ceil(8)];
        let first = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: the buffer holds `size` bytes at least and lives past the reading.
        let answered = unsafe {
            GetAdaptersAddresses(u32::from(AF_INET), flags, ptr::null(), first, &mut size)
        };
        match answered {
            // SAFETY: the call wrote a list of adapters in the buffer.
            NO_ERROR => return unsafe { adapters(first) },
            ERROR_BUFFER_OVERFLOW => {}
            _ => break,
        }
    }
    Vec::new()
}

/// # Safety
///
/// `next` must be null or an adapter of a list written by `GetAdaptersAddresses`, whose
/// buffer is still there.
unsafe fn adapters(mut next: *const IP_ADAPTER_ADDRESSES_LH) -> Vec<Adapter> {
    let mut found = Vec::new();
    // SAFETY: as promised by the caller, and so for each following one.
    while let Some(adapter) = unsafe { next.as_ref() } {
        let kind = adapter.IfType;
        // SAFETY: the list of the addresses of this adapter.
        let addresses = unsafe { addresses(adapter.FirstUnicastAddress) };
        found.extend(
            addresses
                .into_iter()
                .map(|address| Adapter { kind, address }),
        );
        next = adapter.Next;
    }
    found
}

/// # Safety
///
/// As [`adapters`], for the addresses of one adapter.
unsafe fn addresses(mut next: *const IP_ADAPTER_UNICAST_ADDRESS_LH) -> Vec<Ipv4Addr> {
    let mut found = Vec::new();
    // SAFETY: as promised by the caller.
    while let Some(entry) = unsafe { next.as_ref() } {
        let socket = entry.Address.lpSockaddr.cast::<SOCKADDR_IN>();
        // SAFETY: an address of the family asked for is a `SOCKADDR_IN`.
        if let Some(socket) = unsafe { socket.as_ref() }
            && socket.sin_family == AF_INET
        {
            // SAFETY: every form of the union is the same four bytes.
            let bytes = unsafe { socket.sin_addr.S_un.S_addr };
            found.push(Ipv4Addr::from(bytes.to_ne_bytes()));
        }
        next = entry.Next;
    }
    found
}
