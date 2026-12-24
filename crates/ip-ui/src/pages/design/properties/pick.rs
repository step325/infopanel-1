//! A file the user chose, brought into the assets of the profile
//! (`ImageProperties.xaml.cs:21-70`, `CustomProperties.xaml.cs:64-107`).

use std::path::Path;

use ip_model::Guid;

use crate::Notice;
use crate::pages::Screen;
use crate::refusal;
use crate::text::media as text;

/// What the dialog of a picture offers: pictures, animations and videos.
pub(super) const MEDIA: [&str; 11] = [
    "jpg", "jpeg", "png", "svg", "gif", "webp", "mp4", "mkv", "webm", "avi", "mov",
];

/// What the dialog of the images of a gauge offers.
pub(super) const GAUGE: [&str; 4] = ["jpg", "jpeg", "png", "gif"];

/// The name `file` has among the assets, or `None` once the user is told why not.
pub(super) fn bring(
    screen: &mut Screen<'_>,
    guid: Guid,
    file: &Path,
    extensions: &[&str],
) -> Option<String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    // Before anything is read: opening a share signs in to its server.
    if let Some(refusal) = refusal::chosen(&file.to_string_lossy()) {
        let message = format!("{name}: {}", refusal.reason());
        let notice = Notice::error(text::REFUSED_TITLE, message);
        screen.state.notify(notice);
        return None;
    }
    // The filter of a dialog does not stop a name that is typed in it.
    let extension = file.extension().and_then(|extension| extension.to_str());
    let known =
        extension.is_some_and(|found| extensions.iter().any(|one| one.eq_ignore_ascii_case(found)));
    if !known {
        let notice = Notice::error(text::COPY_FAILED, text::unsupported(&name));
        screen.state.notify(notice);
        return None;
    }
    match screen.state.store.add_asset(&guid, file) {
        Ok(taken) => Some(taken),
        Err(error) => {
            screen.fail(text::COPY_FAILED, &error);
            None
        }
    }
}
