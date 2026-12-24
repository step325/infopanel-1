use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ip_svg::Reader;

use super::pool::THREADS;
use super::{Content, Loader};
use crate::image::Network;
use crate::image::asset::Prepared;
use crate::image::helper_path;
use crate::image::source::NOT_LOCAL;

const TIME: Duration = Duration::from_secs(30);

fn answer(loader: &mut Loader) -> Result<Prepared, String> {
    assert!(loader.wait(TIME));
    let [loaded] = <[_; 1]>::try_from(loader.take()).ok().unwrap();
    match loaded.content {
        Content::First(content) => content,
        Content::Sized(..) => panic!("another size"),
    }
}

/// Reading and drawing an SVG may take long: it is done here, as the C# does it in a
/// task, so that the drawing thread only gets pixels.
#[test]
fn an_svg_arrives_already_drawn() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/images/assets");
    let file = folder.join("00000000-0000-0000-0000-000000000000/shape.svg");
    let mut loader = Loader {
        svg: Some(Reader::new(helper_path::svg_reader())),
        ..Loader::default()
    };
    loader.request(&file.to_string_lossy(), false);
    let Ok(Prepared::Svg { picture, .. }) = answer(&mut loader) else {
        panic!("no picture");
    };
    assert_eq!(picture.size, (60, 40));
}

/// What no check before has stopped is stopped where the file would be opened.
#[test]
fn a_network_path_from_a_profile_is_not_opened() {
    let mut loader = Loader::default();
    loader.request("//server/share/a.png", false);
    assert_eq!(answer(&mut loader).err().as_deref(), Some(NOT_LOCAL));
}

/// A device that never ends and a pipe nobody writes to would hold a thread for good.
#[cfg(unix)]
#[test]
fn only_regular_files_are_read() {
    let pipe = std::env::temp_dir().join(format!("ip-render-pipe-{}", std::process::id()));
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let folder = std::env::temp_dir();
    let paths = [
        "/dev/zero".to_owned(),
        pipe.to_string_lossy().into_owned(),
        folder.to_string_lossy().into_owned(),
    ];
    let mut loader = Loader::default();
    for path in &paths {
        loader.request(path, false);
        let reason = answer(&mut loader).err();
        assert_eq!(reason.as_deref(), Some("not a regular file"), "{path}");
    }
    std::fs::remove_file(pipe).unwrap();
}

/// A network that answers nobody until the test says so, and counts who is waiting.
#[derive(Default)]
struct Gate {
    state: Mutex<(usize, bool)>,
    moved: Condvar,
}

impl Network for Gate {
    fn get(&self, _: &str) -> Result<Vec<u8>, String> {
        let mut state = self.state.lock().unwrap();
        state.0 += 1;
        let _open = self.moved.wait_while(state, |state| !state.1).unwrap();
        Err("closed".to_owned())
    }
}

#[test]
fn loads_past_the_limit_wait_without_a_thread() {
    let gate = Arc::new(Gate::default());
    let mut loader = Loader {
        network: Some(gate.clone()),
        ..Loader::default()
    };
    for i in 0..3 * THREADS {
        loader.request(&format!("http://example.test/{i}"), false);
    }
    let asked = || gate.state.lock().unwrap().0;
    let started = Instant::now();
    while asked() < THREADS {
        assert!(started.elapsed() < TIME);
        thread::sleep(Duration::from_millis(1));
    }
    thread::sleep(Duration::from_millis(200));
    assert_eq!(asked(), THREADS);
    gate.state.lock().unwrap().1 = true;
    gate.moved.notify_all();
    assert!(loader.wait(TIME));
    assert_eq!(loader.take().len(), 3 * THREADS);
}
