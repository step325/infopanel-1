use ip_dotnet::Culture;

use super::{is_web_address, memory};

/// Observed with `tools/oracle/ui-pages`.
#[test]
fn memory_is_written_as_the_original_writes_it() {
    for (bytes, shown) in [
        (0, "0.0 MB"),
        (52_429, "0.1 MB"),
        (262_144, "0.2 MB"),
        (1_310_720, "1.2 MB"),
        (2_883_584, "2.8 MB"),
        (1_073_741_823, "1024.0 MB"),
        (1_073_741_824, "1.0 GB"),
        (1_610_612_736, "1.5 GB"),
    ] {
        assert_eq!(memory(bytes, &Culture::INVARIANT), shown, "{bytes}");
    }
}

#[test]
fn only_web_addresses_are_opened() {
    for yes in ["https://example.org", "HTTP://example.org"] {
        assert!(is_web_address(yes), "{yes}");
    }
    for no in [
        "file:///etc/passwd",
        r"C:\a.exe",
        "calc",
        "",
        "https:/x",
        "é",
    ] {
        assert!(!is_web_address(no), "{no}");
    }
}
