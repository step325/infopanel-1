//! What may enter the assets of a profile: an elevated program copies there files named
//! by documents anyone of the user can write.

/// The extensions of the pictures, animations and videos the program shows, as the file
/// dialog of the interface offers them.
pub const MEDIA_EXTENSIONS: [&str; 11] = [
    "jpg", "jpeg", "png", "svg", "gif", "webp", "mp4", "mkv", "webm", "avi", "mov",
];

/// Whether `name` is that of an image or a video: its last extension is one of
/// [`MEDIA_EXTENSIONS`], whatever its case. That the name itself is one the program can
/// write is judged apart, see `name::is_safe`.
pub(crate) fn is_media(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let known = MEDIA_EXTENSIONS
        .iter()
        .any(|one| one.eq_ignore_ascii_case(extension));
    !stem.is_empty() && known
}
