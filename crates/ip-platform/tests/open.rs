//! What may be opened with the program the system associates: folders and text files
//! that exist on this computer, and `https` addresses.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::fs;

use claim::Data;
use ip_platform::{ADDRESSES, OpenRefusal, OpenTarget, judge_target};

#[test]
fn the_addresses_the_program_proposes_are_opened() {
    assert_eq!(
        ADDRESSES,
        [
            "https://pawnio.eu/",
            "https://github.com/step325/infopanel-1/releases",
            "https://www.hwinfo.com/download/",
            "https://github.com/emaspa/infopanel-guide",
            // `HwInfoSensors.xaml.cs:194`, `UsbPanelsPage.xaml:67`, `AboutPage.xaml:49`.
            "https://www.hwinfo.com/",
            "https://www.nxelec.com/service/beadatools/",
            "https://github.com/habibrehmansg/infopanel",
            "https://github.com/step325/infopanel-1",
        ]
    );
    for address in ADDRESSES {
        assert_eq!(judge_target(address), opened(address), "{address}");
    }
}

fn opened(address: &str) -> Result<OpenTarget, OpenRefusal> {
    Ok(OpenTarget::Address(address.to_owned()))
}

/// Explorer opens them with the rights of the user, so those of plugins and licenses,
/// which are not known beforehand, pass too.
#[test]
fn any_well_formed_https_address_is_opened() {
    let longest = format!("https://a.example/{}", "x".repeat(2048 - 18));
    for address in [
        "https://pawnio.eu",
        "https://pawnio.eu/x",
        "https://pawnio.eu.example.org/",
        "https://localhost",
        "https://xn--caf-dma.example/a%20b?c=d&e=f#g",
        "https://example.org/a@b",
        "https://example.org?mail=a@b.c",
        "https://pawnio.eu:443/",
        "https://pawnio.eu:8443",
        "https://localhost:65535/x?y#z",
        "HTTPS://pawnio.eu/",
        "Https://pawnio.eu/",
        "https://[::1]/",
        "https://[2001:db8::1]:8443/x",
        "https://[::ffff:192.0.2.1]",
        longest.as_str(),
    ] {
        assert_eq!(judge_target(address), opened(address), "{address}");
    }
}

#[test]
fn any_other_address_is_refused() {
    let too_long = format!("https://a.example/{}", "x".repeat(2048 - 17));
    let refused = [
        "http://pawnio.eu/",
        "https:/pawnio.eu/",
        "https:pawnio.eu",
        "https://",
        "https:///etc/passwd",
        "https://?q",
        "https://user@pawnio.eu/",
        "https://user:secret@pawnio.eu/",
        "https://pawnio.eu:/",
        "https://pawnio.eu:65536/",
        "https://pawnio.eu:000443/",
        "https://pawnio.eu:+443/",
        "https://pawnio.eu:44a/",
        "https://pawnio.eu:443:443/",
        "https://:443/",
        "https://pawnio.eu:443@example.org/",
        "https://[::1/",
        "https://::1/",
        "https://[]/",
        "https://[pawnio.eu]/",
        "https://[::1]x/",
        "https://[::1].example.org/",
        "https://[fe80::1%25eth0]/",
        "https://user@[::1]/",
        r"https://pawnio.eu\@example.org/",
        "https://a_b.example/",
        "https://pawnio.eu/ ",
        "https://pawnio.eu/a b",
        "https://pawnio.eu/\"",
        "https://pawnio.eu/'",
        "https://pawnio.eu/`",
        "https://pawnio.eu/\r\n",
        "https://pawnio.eu/\t",
        "https://pawnio.eu/\u{7f}",
        "https://pawnio.eu/caf\u{e9}",
        "https://p\u{430}wnio.eu/",
        "ms-settings:display",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "shell:startup",
        too_long.as_str(),
    ];
    for address in refused {
        assert_eq!(
            judge_target(address),
            Err(OpenRefusal::Address),
            "{address:?}"
        );
    }
    // With a space ahead it is not an address, and is not a full path either.
    assert_eq!(
        judge_target(" https://pawnio.eu/"),
        Err(OpenRefusal::NotLocal)
    );
}

#[test]
fn a_folder_and_a_text_file_that_exist_are_opened() {
    let data = Data::new("open");
    let folder = data.0.to_str().unwrap();
    // The trailing separator keeps the system from running `folder.exe` beside it.
    let Ok(OpenTarget::Folder(found)) = judge_target(folder) else {
        panic!("{:?}", judge_target(folder));
    };
    assert!(found.to_str().unwrap().ends_with(std::path::MAIN_SEPARATOR));
    for name in [
        "plugin.dll.ini",
        "a.JSON",
        "config.xml",
        "a.config",
        "log.log",
    ] {
        let file = data.0.join(name);
        fs::write(&file, "x").unwrap();
        let text = file.to_str().unwrap();
        assert_eq!(
            judge_target(text),
            Ok(OpenTarget::File(file.clone())),
            "{name}"
        );
    }
}

#[test]
fn what_the_system_would_run_is_refused() {
    let data = Data::new("run");
    let names = [
        "a.exe", "a.bat", "a.cmd", "a.ps1", "a.vbs", "a.js", "a.lnk", "a.msi", "noext",
    ];
    for name in names {
        let file = data.0.join(name);
        fs::write(&file, "x").unwrap();
        let found = judge_target(file.to_str().unwrap());
        assert_eq!(found, Err(OpenRefusal::Type), "{name}");
    }
    // Windows drops these endings, and reads a colon as a stream of the file before it.
    for name in ["a.exe.", "a.exe ", "a.exe::$DATA", "a.txt:b.exe"] {
        let path = data.0.join(name);
        let found = judge_target(path.to_str().unwrap());
        assert_eq!(found, Err(OpenRefusal::Name), "{name}");
    }
}

#[test]
fn a_path_that_is_not_an_existing_one_of_this_computer_is_refused() {
    let data = Data::new("where");
    let missing = data.0.join("missing.ini");
    assert_eq!(
        judge_target(missing.to_str().unwrap()),
        Err(OpenRefusal::Missing)
    );
    for path in ["", "plugin.ini", "./plugin.ini", "..", r"C:plugin.ini"] {
        assert_eq!(judge_target(path), Err(OpenRefusal::NotLocal), "{path:?}");
    }
    for path in [
        r"\\server\share\a.ini",
        "//server/share",
        r"\\?\C:\a.ini",
        "/tmp/CON",
    ] {
        assert_eq!(judge_target(path), Err(OpenRefusal::NotLocal), "{path:?}");
    }
    let nul = format!("{}\0.exe", data.0.display());
    assert_eq!(judge_target(&nul), Err(OpenRefusal::Name));
}
