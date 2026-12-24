//! What a request target asks for. Every part of it is checked here: nothing else of
//! it is used, and none of it names a file.

/// Encoding of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ImageFormat {
    Png,
    Jpeg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    Index,
    Viewer(usize),
    Image(usize, ImageFormat),
    BadFormat,
    NotFound,
}

/// Digits only: the original takes what `int.TryParse` takes, sign included.
fn position(word: &str) -> Option<usize> {
    if !word.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    word.parse().ok()
}

/// The `format` parameter, PNG without it. Other parameters, such as the `t` the page
/// adds to defeat caches, are ignored.
fn format(query: &str) -> Option<ImageFormat> {
    let asked = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("format="));
    match asked {
        None => Some(ImageFormat::Png),
        Some(value) if value.eq_ignore_ascii_case("png") => Some(ImageFormat::Png),
        Some(value) if value.eq_ignore_ascii_case("jpg") => Some(ImageFormat::Jpeg),
        Some(value) if value.eq_ignore_ascii_case("jpeg") => Some(ImageFormat::Jpeg),
        Some(_) => None,
    }
}

/// The authority of a target in absolute form, and what follows it.
fn absolute(target: &str) -> Option<(&str, &str)> {
    let rest = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    Some(rest.split_at(end))
}

/// The server a target in absolute form names; an empty one leads nowhere.
pub(crate) fn authority(target: &str) -> Option<&str> {
    let (authority, _) = absolute(target)?;
    (!authority.is_empty()).then_some(authority)
}

/// Path and query, without the `http://authority` that a client set up with an HTTP
/// proxy puts in front of them. None when the authority is empty.
fn split(target: &str) -> Option<(&str, &str)> {
    let Some((authority, after)) = absolute(target) else {
        return Some(target.split_once('?').unwrap_or((target, "")));
    };
    let (path, query) = after.split_once('?').unwrap_or((after, ""));
    let path = if path.is_empty() { "/" } else { path };
    (!authority.is_empty()).then_some((path, query))
}

/// Like ASP.NET Core, one trailing slash and the case of `image` do not matter.
pub(crate) fn route(target: &str) -> Route {
    let Some((path, query)) = split(target) else {
        return Route::NotFound;
    };
    let Some(rest) = path.strip_prefix('/') else {
        return Route::NotFound;
    };
    if rest.is_empty() {
        return Route::Index;
    }
    let mut parts = rest.strip_suffix('/').unwrap_or(rest).split('/');
    let Some(index) = parts.next().and_then(position) else {
        return Route::NotFound;
    };
    match (parts.next(), parts.next()) {
        (None, _) => Route::Viewer(index),
        (Some(word), None) if word.eq_ignore_ascii_case("image") => {
            format(query).map_or(Route::BadFormat, |format| Route::Image(index, format))
        }
        _ => Route::NotFound,
    }
}
