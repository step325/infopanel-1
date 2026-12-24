//! `profiles.xml` and the `Profile.xml` of an archive.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]
mod common;

use common::{data, text_of};
use ip_model::{
    FileFormat, Guid, Layout, Listed, ModelError, Profile, Profiles, TargetWindow, read_profile,
    read_profiles, write_profile, write_profiles,
};

const FIRST: &str = "b1480583-5510-4f08-9ecb-acc427ab1afe";

fn guid(text: &str) -> Guid {
    text.parse().unwrap()
}

fn load(name: &str) -> Profiles {
    read_profiles(&data(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn known(list: &Profiles) -> Vec<Profile> {
    list.profiles
        .iter()
        .filter_map(Listed::known)
        .cloned()
        .collect()
}

/// The profile as if the program had just created it.
fn forget(mut profile: Profile) -> Profile {
    profile.layout = Layout::default();
    if let Some(window) = &mut profile.target_window {
        window.layout = Layout::default();
    }
    profile
}

fn saved_as(profiles: Vec<Profile>, format: FileFormat) -> String {
    let profiles = profiles.into_iter().map(Listed::Known).collect();
    String::from_utf8(write_profiles(&Profiles { profiles, format })).unwrap()
}

/// The `Second <screen>` profile of the oracle (`Values.cs`).
fn custom() -> Profile {
    let window = TargetWindow {
        x: -1920,
        y: 8,
        width: 1920,
        height: 1080,
        device_name: Some(r"\\.\DISPLAY2".into()),
        layout: Layout::default(),
    };
    Profile {
        guid: guid(FIRST),
        name: "Second <screen> & \"co\"".into(),
        width: 1920,
        height: 480,
        drag: false,
        background_color: "#80000000".into(),
        active: false,
        topmost: true,
        font: "Segoe UI".into(),
        font_size: 48,
        color: "#FF00FF00".into(),
        window_x: -15,
        window_y: 25,
        target_window: Some(window),
        resize: false,
        strict_window_matching: true,
        trigger_process_names: Some("game.exe, another.exe".into()),
        is_selected: true,
        show_fps: true,
        open_gl: true,
        font_scale: 1.5,
        layout: Layout::default(),
    }
}

/// Observed: the sample of the Linux port and the files of the oracle.
#[test]
fn profile_files_are_kept_byte_for_byte() {
    for name in ["profiles", "default", "custom", "empty"] {
        let path = match name {
            "profiles" => "profiles.xml".to_owned(),
            other => format!("oracle/config/profiles_{other}.xml"),
        };
        assert_eq!(write_profiles(&load(&path)), data(&path), "{path}");
    }
    let path = "oracle/config/profile_archive.xml";
    let (profile, format) = read_profile(&data(path)).unwrap();
    assert_eq!(write_profile(&profile, &format), data(path));
    assert_eq!(forget(profile), custom());
}

/// Observed: what .NET wrote for every property, and a new profile written the same.
#[test]
fn every_property_is_read_and_written_as_dotnet_does() {
    let read: Vec<_> = known(&load("oracle/config/profiles_custom.xml"))
        .into_iter()
        .map(forget)
        .collect();
    assert_eq!(read[0], custom());
    let window = read[1].target_window.as_ref().unwrap();
    assert_eq!((window.width, &window.device_name), (800, &None));
    assert_eq!(read[1].font_scale, 1.0 / 3.0);
    let written = saved_as(read, FileFormat::windows());
    assert_eq!(written, text_of("oracle/config/profiles_custom.xml"));
    let new = Profile {
        guid: guid(FIRST),
        font: "Arial".into(),
        ..Profile::default()
    };
    let written = saved_as(vec![new], FileFormat::windows());
    assert_eq!(written, text_of("oracle/config/profiles_default.xml"));
}

/// Observed: documents written by hand, against what .NET saves after reading them.
/// `normalize` is what its setters do.
#[test]
fn hand_written_profiles_are_read_as_dotnet_reads_them() {
    for case in ["no_elements", "any_order", "setters", "target_window"] {
        let mut list = load(&format!("oracle/config/read_profile_{case}.in.xml"));
        list.normalize();
        let mut profiles: Vec<_> = known(&list).into_iter().map(forget).collect();
        for profile in profiles.iter_mut().filter(|_| case != "setters") {
            profile.font = "Arial".into();
        }
        let expected = text_of(&format!("oracle/config/read_profile_{case}.out.xml"));
        assert_eq!(saved_as(profiles, FileFormat::unix()), expected, "{case}");
    }
}

/// Observed: .NET refuses these files. Keeping the profile is a choice of this port.
#[test]
fn a_profile_dotnet_refuses_is_kept_as_it_is() {
    let cases = [
        ("bad_number", "<Width>wide</Width>"),
        ("bad_guid", "<Guid>none</Guid>"),
    ];
    for (case, refused) in cases {
        let path = format!("oracle/config/read_profile_{case}.in.xml");
        let list = load(&path);
        assert!(
            matches!(&list.profiles[..], [Listed::Opaque(o)] if o.problem().is_some()),
            "{case}"
        );
        let written = String::from_utf8(write_profiles(&list)).unwrap();
        assert!(written.contains(refused), "{written}");
    }
}

/// Observed input; keeping what .NET drops is a choice of this port.
#[test]
fn unknown_and_repeated_elements_are_kept() {
    let list = load("oracle/config/read_profile_any_order.in.xml");
    let written = String::from_utf8(write_profiles(&list)).unwrap();
    let kept = [
        "    <Stranger>x</Stranger>",
        "    <Name>second</Name>",
        "  </Profile>\n  <Stranger />",
    ];
    for part in kept {
        assert!(written.contains(part), "{part}: {written}");
    }
}

/// Deduced: where a property that was absent goes.
#[test]
fn a_property_set_later_is_added_in_its_place() {
    let mut list = load("profiles.xml");
    let Some(Listed::Known(profile)) = list.profiles.first_mut() else {
        panic!("{list:?}");
    };
    assert_eq!((profile.active, profile.font.as_str()), (false, "Inter"));
    profile.target_window = Some(TargetWindow::default());
    profile.trigger_process_names = Some("a.exe".into());
    let written = String::from_utf8(write_profiles(&list)).unwrap();
    let at = |part: &str| {
        written
            .find(part)
            .unwrap_or_else(|| panic!("{part}: {written}"))
    };
    assert!(at("<WindowY>") < at("<TargetWindow>"));
    assert!(at("</TargetWindow>") < at("<Resize>"));
    assert!(at("<StrictWindowMatching>") < at("<TriggerProcessNames>"));
    assert!(at("<TriggerProcessNames>") < at("<IsSelected>"));
}

/// Deduced: a damaged or different document is an error, never an empty list.
#[test]
fn another_document_is_not_an_empty_list() {
    let settings = read_profiles(&data("settings.xml"));
    assert_eq!(settings, Err(ModelError::WrongRoot("Settings".into())));
    assert!(read_profile(&data("profiles.xml")).is_err());
    assert!(read_profiles(b"<ArrayOfProfile><Profile>").is_err());
}
