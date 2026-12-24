//! The names by which others on the network may call this computer. They are only
//! compared with what a browser writes in `Host`: never sent, never logged.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// The name of this computer and, where it is in a domain, its full name; none that
/// cannot be read.
pub fn host_names() -> Vec<String> {
    once(found())
}

#[cfg(windows)]
fn found() -> Vec<String> {
    windows::host_names()
}

#[cfg(not(windows))]
fn found() -> Vec<String> {
    let name = std::fs::read_to_string("/proc/sys/kernel/hostname");
    name.into_iter().collect()
}

/// Each name once, trimmed, the empty ones left out.
fn once(names: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for name in names.iter().map(|name| name.trim()) {
        let again = kept.iter().any(|other| other.eq_ignore_ascii_case(name));
        if !name.is_empty() && !again {
            kept.push(name.to_owned());
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::once;

    #[test]
    fn a_name_given_twice_or_empty_is_kept_once_or_not_at_all() {
        let names = ["PC\n", "pc", "", " ", "pc.example.lan"];
        let found = once(names.map(str::to_owned).to_vec());
        assert_eq!(found, ["PC", "pc.example.lan"]);
    }
}
