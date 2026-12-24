//! A renderer as the program makes it, for the windows and for a still picture.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ip_render::Renderer;

use crate::network::HttpImages;

/// Where `ffmpeg` and `ffprobe` are taken from on Windows: the folder of the program
/// alone, never `PATH` (`PIANO.md`, "Programma elevato", point 5). `None` elsewhere,
/// for beside the program and in `PATH`.
fn ffmpeg_folders(program: &Path) -> Option<Vec<PathBuf>> {
    cfg!(windows).then(|| vec![program.to_path_buf()])
}

/// A renderer with the assets, the SVG helper beside the program and the network.
pub(crate) fn renderer(assets: PathBuf, program: &Path) -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_assets_folder(assets);
    let helper = format!("infopanel-svg{}", std::env::consts::EXE_SUFFIX);
    renderer.set_svg_reader(program.join(helper));
    if let Some(folders) = ffmpeg_folders(program) {
        renderer.set_ffmpeg_folders(folders);
    }
    renderer.set_network(Arc::new(HttpImages::new()));
    renderer
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ffmpeg_folders;

    #[test]
    fn on_windows_ffmpeg_is_taken_from_the_folder_of_the_program_alone() {
        let program = Path::new("program");
        let wanted = cfg!(windows).then(|| vec![program.to_path_buf()]);
        assert_eq!(ffmpeg_folders(program), wanted);
    }
}
