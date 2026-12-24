//! What may be opened with the program the system associates: folders and text files
//! that exist on this computer, and the addresses of a fixed list.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::fs;

use claim::Data;
use ip_platform::{ADDRESSES, OpenRefusal, OpenTarget, judge_target};

#[test]
fn only_the_addresses_of_the_list_are_opened() {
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
        assert_eq!(judge_target(address), Ok(OpenTarget::Address(address)));
    }
    let refused = [
        "http://pawnio.eu/",
        "https://pawnio.eu",
        "https://pawnio.eu/x",
        "https://pawnio.eu/ ",
        "https://pawnio.eu.example.org/",
        "ms-settings:display",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "shell:startup",
    ];
    for address in refused {
        assert_eq!(
            judge_target(address),
            Err(OpenRefusal::Address),
            "{address}"
        );
    }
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
