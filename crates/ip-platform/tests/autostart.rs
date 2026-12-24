//! The scheduled task that starts the program at logon (`ConfigModel.cs:370-409`). The
//! XML is deduced from the properties the original sets; that the system accepts it is
//! tried in `src/autostart/windows/tests.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use ip_platform::{Autostart, TASK_NAME, task_xml};

#[test]
fn the_task_has_what_the_original_sets() {
    let xml = task_xml(r"C:\Tools & <co>\infopanel-rs.exe", 5, r"PC\me");
    let wanted = [
        "<LogonTrigger>",
        "<Delay>PT5S</Delay>",
        r"<UserId>PC\me</UserId>",
        "<LogonType>InteractiveToken</LogonType>",
        "<RunLevel>HighestAvailable</RunLevel>",
        "<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
        "<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>",
        "<AllowStartOnDemand>true</AllowStartOnDemand>",
        "<AllowHardTerminate>true</AllowHardTerminate>",
        "<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>",
        r"<Command>C:\Tools &amp; &lt;co&gt;\infopanel-rs.exe</Command>",
        "<Description>Runs infopanel-rs on startup.</Description>",
    ];
    for part in wanted {
        assert!(xml.contains(part), "{part} missing from {xml}");
    }
    assert!(!xml.contains("Habib"), "{xml}");
}

#[test]
fn no_delay_is_written_for_none_or_a_negative_one() {
    for delay in [0, -3] {
        assert!(
            !task_xml("a.exe", delay, "me").contains("<Delay>"),
            "{delay}"
        );
    }
    assert!(task_xml("a.exe", 90, "me").contains("<Delay>PT90S</Delay>"));
}

/// The task of the C# program, `InfoPanel`, can never be named.
#[test]
fn only_a_task_of_this_program_can_be_touched() {
    assert_eq!(TASK_NAME, "infopanel-rs");
    assert_eq!(Autostart::new().name(), TASK_NAME);
    assert!(Autostart::named("infopanel-rs-test-1").is_ok());
    for name in [
        "InfoPanel",
        "infopanel",
        r"\InfoPanel",
        r"infopanel-rs\..\InfoPanel",
        "",
        "x",
    ] {
        assert!(Autostart::named(name).is_err(), "{name:?}");
    }
}
