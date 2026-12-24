//! The names of this computer, which the web server accepts in `Host`. The nearest test
//! is that of the adapters, which gives addresses and no names.

#![allow(clippy::unwrap_used)]

use ip_platform::host_names;

/// A name is one a browser can put in `Host`: no space, no separator, not twice.
#[test]
fn every_name_is_given_once_and_can_stand_in_a_host_header() {
    let names = host_names();
    let usable = |name: &String| {
        let allowed = |byte: u8| !b" /\\:".contains(&byte);
        !name.is_empty() && name.bytes().all(allowed)
    };
    assert!(names.iter().all(usable), "{}", names.len());
    for (at, name) in names.iter().enumerate() {
        let again = names[at + 1..]
            .iter()
            .any(|other| other.eq_ignore_ascii_case(name));
        assert!(!again, "given twice");
    }
}

/// Every computer has one; what it is stays out of what a failure prints.
#[test]
fn this_computer_has_a_name() {
    assert!(!host_names().is_empty());
}
