//! What of an address may be written: the log, and what `--render-once` prints, are what
//! a user sends to get help. Paths of files stay whole.

use ip_render::ImageLoadError;

const HIDDEN: &str = "***";

/// `message` with no user, password, query or fragment in the addresses it holds.
pub(crate) fn words(message: &str) -> String {
    let words: Vec<String> = message.split(' ').map(word).collect();
    words.join(" ")
}

/// The line that tells a picture that was not loaded, with no user, password, query or
/// fragment of an address, in the address itself or in what went wrong with it.
pub(crate) fn picture_not_loaded(error: &ImageLoadError) -> String {
    let source = address(&error.source);
    let reason = error.reason.replace(&error.source, &source);
    format!("picture not loaded: {source}: {}", words(&reason))
}

fn word(word: &str) -> String {
    if word.contains("://") {
        address(word)
    } else {
        word.to_owned()
    }
}

/// Whether what has no `scheme://` is the path of a file rather than an address written
/// without its scheme: no path of Windows holds a `?`.
fn is_file(source: &str) -> bool {
    let drive = source.get(1..3).is_some_and(|s| s == ":\\" || s == ":/");
    let user = source.split_once('@').is_some_and(|(u, _)| u.contains(':'));
    drive || source.starts_with(['/', '\\']) || !(user || source.contains('?'))
}

fn address(source: &str) -> String {
    match source.split_once("://") {
        Some((scheme, rest)) => format!("{scheme}://{}", after_scheme(rest)),
        None if is_file(source) => source.to_owned(),
        None => after_scheme(source),
    }
}

/// `user:password@host/path?query#fragment` as `host/path?***`.
fn after_scheme(rest: &str) -> String {
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    // A password with `/`, `?` or `#` that was not escaped runs past what reads as the
    // host: with an `@` further on there is no telling where it ends.
    let user = authority.contains('@') || authority.contains(':') && !authority.ends_with(']');
    if user && tail.contains('@') {
        return HIDDEN.to_owned();
    }
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    match tail.find(['?', '#']) {
        Some(at) => format!("{host}{}{HIDDEN}", &tail[..=at]),
        None => format!("{host}{tail}"),
    }
}

#[cfg(test)]
mod tests {
    use ip_render::ImageLoadError;

    use super::picture_not_loaded;

    fn told(source: &str, reason: &str) -> String {
        picture_not_loaded(&ImageLoadError {
            source: source.to_owned(),
            reason: reason.to_owned(),
        })
    }

    fn written(source: &str) -> String {
        let line = told(source, "why");
        let line = line.strip_prefix("picture not loaded: ");
        line.and_then(|l| l.strip_suffix(": why"))
            .unwrap_or_default()
            .to_owned()
    }

    #[test]
    fn an_address_loses_its_user_its_query_and_its_fragment() {
        for (source, expected) in [
            ("http://u:pw@cam/a.png?token=abc", "http://cam/a.png?***"),
            ("HTTPS://u@cam:81/a.png#key", "HTTPS://cam:81/a.png#***"),
            ("http://cam?token=a@b", "http://cam?***"),
            ("rtsp://u:p@ss@10.0.0.2/live", "rtsp://10.0.0.2/live"),
            ("http://[::1]:80/a@2x.png", "http://***"),
            ("http://[::1]/a@2x.png", "http://[::1]/a@2x.png"),
            ("http://cam/a@2x.png", "http://cam/a@2x.png"),
            // Written without a scheme, as only a file edited by hand can have it.
            ("u:pw@cam/a.png", "cam/a.png"),
            ("cam/a.png?token=abc", "cam/a.png?***"),
        ] {
            assert_eq!(written(source), expected, "{source}");
        }
    }

    #[test]
    fn a_password_that_was_not_escaped_is_not_written_in_part() {
        for source in [
            "http://admin:pa#ss@cam/a.png",
            "http://admin:pa?ss@cam/a.png",
            "http://admin:12/34@cam/a.png",
            "http://admin:p@ss/w@cam/a.png",
        ] {
            assert_eq!(written(source), "http://***", "{source}");
        }
    }

    #[test]
    fn the_path_of_a_file_stays_whole() {
        for path in [
            r"C:\panel\pictures #1\me@home.png",
            "D:/a?b.png",
            "/home/me/cover#2.png",
            r"\\server\share\a.png",
            "..\\up.png",
            "photo@2x.png",
        ] {
            assert_eq!(written(path), path);
        }
    }

    #[test]
    fn what_went_wrong_does_not_repeat_the_secrets() {
        let source = "http://u:pw@cam/a.png?token=abc";
        let reason = format!("bad uri: {source} is missing host");
        let line = told(source, &reason);
        assert!(!line.contains("pw") && !line.contains("abc"), "{line}");
        assert!(line.ends_with("is missing host"), "{line}");
        // Another address, as of a redirection.
        let line = told("http://cam/a.png", "to https://k:s3@cdn/b?sig=xyz failed");
        assert!(line.ends_with("to https://cdn/b?*** failed"), "{line}");
    }
}
