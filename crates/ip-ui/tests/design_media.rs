//! Choosing pictures and videos: the copy into the assets of the profile and the paths
//! the program refuses (`ImageProperties.xaml.cs:21-70`). Nearest: `design_list.rs`,
//! which marks a refused row and picks nothing.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::path::PathBuf;

use common::*;
use ip_model::{DisplayItem, ImageItem, ImageProperties};

const REFUSED: &str = "network and device paths are not opened";

fn picture(path: Option<&str>, relative: bool) -> DisplayItem {
    let mut item = ImageItem::default();
    item.base.name = "p".into();
    item.image.file_path = path.map(str::to_owned);
    item.image.relative_path = relative;
    DisplayItem::Image(item)
}

fn image(ui: &Ui) -> ImageProperties {
    read!(ui, DisplayItem::Image).image
}

/// Opens the page and chooses `file` in the dialog of the system.
fn chosen(dir: &TempDir, file: PathBuf) -> Ui {
    let mut ui = opened(dir, picture(None, false));
    ui.state_mut().backend_mut().file = Some(file);
    click(&mut ui, "Select Media");
    ui
}

#[test]
fn a_chosen_file_is_copied_into_the_assets_of_the_profile() {
    let dir = TempDir::new();
    let mut ui = chosen(&dir, a_file(&dir, "Logo.PNG", "one"));
    assert_eq!(assets(&ui), ["Logo.PNG"]);
    let taken = image(&ui);
    assert!(taken.relative_path);
    assert_eq!(taken.file_path.as_deref(), Some("Logo.PNG"));
    assert_eq!(base_of(&ui).name, "Logo.PNG");
    let asked = &ui.state().backend().asked_extensions;
    let all = "jpg jpeg png svg gif webp mp4 mkv webm avi mov";
    assert_eq!(asked.join(" "), all);
    let folder = ui.state().state().store.dir().assets(&guid(1));
    assert!(says(&ui, "Path"));
    let shown = folder.join("Logo.PNG").display().to_string();
    assert!(ui.state().state().store.dir().assets(&guid(1)).is_dir());
    assert!(shows_value(&ui, "Path", &shown));
    // Another file of the same name does not take the place of the first one.
    ui.state_mut().backend_mut().file = Some(a_file(&dir, "Logo.PNG", "two"));
    click(&mut ui, "Select Media");
    assert_eq!(assets(&ui), ["Logo (2).PNG", "Logo.PNG"]);
    assert_eq!(image(&ui).file_path.as_deref(), Some("Logo (2).PNG"));
}

#[test]
fn a_network_or_device_path_is_refused_with_the_reason_and_nothing_changes() {
    for path in [
        r"\\server\share\a.png",
        "//server/share/a.png",
        r"C:\x\CON.png",
    ] {
        let dir = TempDir::new();
        let ui = chosen(&dir, PathBuf::from(path));
        assert!(says(&ui, REFUSED), "{path}");
        assert_eq!(image(&ui), ImageProperties::default(), "{path}");
        assert!(assets(&ui).is_empty());
    }
}

#[test]
fn a_file_of_another_type_or_that_cannot_be_read_is_not_taken() {
    let dir = TempDir::new();
    let ui = chosen(&dir, a_file(&dir, "a.exe", "x"));
    assert!(says(&ui, "not one of the supported types"));
    assert!(assets(&ui).is_empty() && image(&ui).file_path.is_none());
    let dir = TempDir::new();
    let ui = chosen(&dir, dir.path().join("gone.png"));
    assert!(says(&ui, "cannot copy"));
    assert_eq!(image(&ui).file_path, None);
}

#[test]
fn a_refused_path_of_a_profile_is_said_beside_its_item() {
    for (path, relative, reason) in [
        (r"\\server\share\a.png", false, REFUSED),
        ("../other/a.png", true, "not a plain file name"),
    ] {
        let dir = TempDir::new();
        let ui = opened(&dir, picture(Some(path), relative));
        // One beside the row, one beside the path of the panel.
        assert_eq!(count_containing(&ui, reason), 2, "{path}");
    }
}

/// With no `ffmpeg`, as the program says it, the row of a video says why it shows
/// nothing; that of a picture says nothing.
#[test]
fn the_row_of_a_video_says_that_videos_cannot_be_played() {
    let why = "FFmpeg was not found: put it next to the program";
    for (file, told) in [("sea.png", false), ("sea.mp4", true)] {
        let dir = TempDir::new();
        let mut ui = design(&dir, vec![picture(Some(file), true)]);
        assert!(!shows(&ui, why), "not before the program has found it out");
        ui.state_mut().state_mut().videos_unavailable = Some(why.to_owned());
        ui.run();
        assert_eq!(shows(&ui, why), told, "{file}");
    }
}
