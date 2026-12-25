//! The cases a second reading found: what stayed whole with no scheme, and what was
//! hidden that had nothing to hide.

use super::{words, written};

#[test]
fn a_user_and_a_password_with_no_scheme_are_hidden_however_they_are_written() {
    for (text, expected) in [
        // A user of a domain, which reads as a path of Windows.
        (r"DOMINIO\utente:pw@cam/a", "cam/a"),
        // A query with no name of a value.
        ("cam/a.png?abc123", "cam/a.png?***"),
        ("cam:80/a.png#tok", "cam:80/a.png#***"),
        ("u:pa ss@cam/a", "***@cam/a"),
    ] {
        assert_eq!(written(text), expected, "{text}");
        assert_eq!(words(text), expected, "{text}");
        let line = format!("no {text} here");
        assert_eq!(words(&line), format!("no {expected} here"), "{text}");
    }
    let domain = r"http://DOMINIO\utente:pa ss@cam/a";
    assert_eq!(words(domain), "http://***@cam/a");
    // A `/` in the password of a user of a domain.
    assert_eq!(words(r"DOMINIO\utente:p/w@cam/a"), "***");
    assert_eq!(written(r"DOMINIO\utente:p/w@cam/a"), "***");
}

#[test]
fn words_joined_as_a_password_that_read_as_a_path_hide_what_each_holds() {
    let share = r"\\srv:share and then admin:secret@cam";
    assert_eq!(words(share), r"\\srv:share and then cam");
    // With the `@` of a password, all of it reads as one address with a `/` in it.
    assert_eq!(words(r"nome:valore C:\x a/b u:pw@host"), "***");
}

#[test]
fn an_at_that_is_of_a_path_or_of_a_later_line_hides_nothing_before_it() {
    for text in [
        "http://cam/@scope/pkg",
        "https://cdn.example.com/npm/@scope/pkg/a.js",
        "my@home/pics/a.png",
    ] {
        assert_eq!(written(text), text);
        assert_eq!(words(text), text);
    }
    // The address is read to its first space: the mail of a later line is not its user.
    let said = "GET https://api.x.com/v1 failed\nwrite to help@example.com";
    let expected = "GET https://api.x.com/v1 failed\nwrite to example.com";
    assert_eq!(words(said), expected);
}

#[test]
fn a_time_or_a_name_before_a_colon_is_no_password() {
    for text in [
        "at 12:30 the camera of a@b.com",
        "error: cannot reach a@b.com",
    ] {
        let expected = text.replace("a@b.com", "b.com");
        assert_eq!(words(text), expected);
    }
}

/// A password cut by a space is looked for on the line of the address: the lines after it
/// stay, each word of them judged by itself.
#[test]
fn what_is_cut_by_a_space_hides_its_own_line_alone() {
    let said = "http://cam:8080/a of u@h\nC:\\pics\\b.png missing";
    assert_eq!(words(said), "http://***\nC:\\pics\\b.png missing");
}
