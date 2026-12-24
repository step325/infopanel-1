//! SVG files downloaded faster than the helper measures them.

use std::collections::HashSet;
use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, Mutex};

use ip_svg::Reader;

use super::{Loader, TIME, arrives};
use crate::image::Network;

/// Addresses ending in `.svg` give an SVG of 4 MiB once, and then fail.
#[derive(Default)]
struct Once(Mutex<HashSet<String>>);

impl Network for Once {
    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        if !url.ends_with(".svg") {
            return Ok(b"a raster picture".to_vec());
        }
        if !self.0.lock().unwrap().insert(url.to_owned()) {
            return Err("gone".to_owned());
        }
        let mut svg = b"<svg>".to_vec();
        svg.resize(4 << 20, b' ');
        Ok(svg)
    }
}

/// Past the bytes that may wait, some threads of the web measure for themselves, but
/// never all of them; and every request is answered in the end.
#[test]
fn large_svgs_behind_a_slow_helper_leave_threads_for_other_downloads() {
    let named = |name: &str| {
        let name = format!("ip-render-room-{}-{name}", std::process::id());
        std::env::temp_dir().join(name)
    };
    let (helper, release) = (named("helper"), named("release"));
    let script = format!(
        "#!/bin/sh\ni=0\nwhile [ ! -e '{}' ] && [ $i -lt 1200 ]; do sleep 0.05; i=$((i + 1)); done\n\
         cat > /dev/null\necho 'error late'\n",
        release.display()
    );
    std::fs::write(&helper, script).unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut loader = Loader {
        svg: Some(Reader::new(helper.clone()).with_limit(2 * TIME)),
        network: Some(Arc::new(Once::default())),
        ..Loader::default()
    };
    const SVGS: usize = 40;
    for i in 0..SVGS {
        loader.request(&format!("http://example.test/{i}.svg"), false);
    }
    let png = "http://example.test/a.png";
    loader.request(png, false);
    let arrived = arrives(&mut loader, png);
    std::fs::write(&release, "").unwrap();
    assert!(arrived);
    assert!(loader.wait(TIME));
    for file in [helper, release] {
        std::fs::remove_file(file).unwrap();
    }
}
