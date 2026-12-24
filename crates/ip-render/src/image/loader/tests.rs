//! What the loader thread does before the drawing thread sees a picture.

use std::path::Path;
use std::time::Duration;

use ip_svg::Reader;

use super::Loader;
use crate::image::asset::Prepared;

#[path = "../../../tests/image_common/helper_path.rs"]
mod helper_path;

/// Reading an SVG may take long: it is done here, as the C# does it in a task, so that
/// the drawing thread only gets the plain document.
#[test]
fn an_svg_arrives_already_read() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/images/assets");
    let file = folder.join("00000000-0000-0000-0000-000000000000/shape.svg");
    let mut loader = Loader {
        svg: Some(Reader::new(helper_path::svg_reader())),
        ..Loader::default()
    };
    loader.request(&file.to_string_lossy());
    assert!(loader.wait(Duration::from_secs(20)));
    let [loaded] = <[_; 1]>::try_from(loader.take()).ok().unwrap();
    assert!(matches!(loaded.content, Ok(Prepared::Svg(_))));
}
