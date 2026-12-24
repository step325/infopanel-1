//! The notification icon: the menu of the original (`MainWindow.xaml:171-260`), the
//! texts of the notifications and the choice of the image in an `.ico` file.

#![allow(clippy::unwrap_used, clippy::panic)]

use ip_platform::{MENU, MenuCommand, MenuEntry, ORIGINAL_ICON, copy_wide, icon_image};

#[test]
fn the_menu_is_that_of_the_original() {
    let shown: Vec<&str> = MENU
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(_, label) => label,
            MenuEntry::Separator => "-",
        })
        .collect();
    let expected = [
        "Open",
        "-",
        "Profiles",
        "Design",
        "-",
        "Updates",
        "Plugins",
        "USB Panels",
        "Settings",
        "Logs",
        "About",
        "-",
        "Exit",
    ];
    assert_eq!(shown, expected);
    for entry in MENU {
        if let MenuEntry::Item(command, _) = entry {
            assert_ne!(command.id(), 0, "zero is no choice");
            assert_eq!(MenuCommand::from_id(command.id()), Some(command));
        }
    }
    assert_eq!(MenuCommand::from_id(0), None);
    assert_eq!(MenuCommand::from_id(99), None);
}

#[test]
fn a_text_is_cut_to_its_buffer_without_splitting_a_character() {
    let mut buffer = [7_u16; 4];
    copy_wide(&mut buffer, "ab");
    assert_eq!(buffer, [97, 98, 0, 0]);
    copy_wide(&mut buffer, "abcdef");
    assert_eq!(buffer, [97, 98, 99, 0]);
    // Two units do not fit in the one that is left.
    copy_wide(&mut buffer, "ab\u{1f600}");
    assert_eq!(buffer, [97, 98, 0, 0]);
    let mut none: [u16; 0] = [];
    copy_wide(&mut none, "a");
}

/// The side of a PNG or of a bitmap of an icon.
fn side(image: &[u8]) -> u32 {
    if image.starts_with(b"\x89PNG") {
        return u32::from_be_bytes(image[16..20].try_into().unwrap());
    }
    u32::from_le_bytes(image[4..8].try_into().unwrap())
}

#[test]
fn the_image_nearest_above_the_size_asked_is_taken() {
    let taken = |wanted| side(icon_image(ORIGINAL_ICON, wanted).unwrap());
    assert_eq!([16, 256, 900].map(taken), [16, 256, 256]);
    assert_eq!(taken(17), taken(20));
    assert!(taken(20) >= 20);
}

#[test]
fn a_file_that_is_not_an_icon_gives_no_image() {
    let cut = &ORIGINAL_ICON[..100];
    for bytes in [&[][..], &[0, 0, 1, 0, 0, 0], &[1, 2, 3, 4, 5, 6, 7], cut] {
        assert_eq!(icon_image(bytes, 16), None);
    }
    // An entry that points outside the file.
    let outside = [
        0, 0, 1, 0, 1, 0, 16, 16, 0, 0, 1, 0, 32, 0, 255, 255, 255, 255, 22, 0, 0, 0,
    ];
    assert_eq!(icon_image(&outside, 16), None);
}
