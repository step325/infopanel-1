//! The pictures of the previews of many profiles. The nearest tests are those of the
//! file above, which tell whose turn it is and draw nothing.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ip_eval::Locale;
use ip_frame::Frame;
use ip_model::{DisplayItem, Guid, ImageItem, Profile};
use ip_plugins::{ImageMemory, ImageOpener, PluginImages};
use ip_render::{Pixels, Renderer, SharedFrames};
use ip_sensors::{History, SensorStore};

use super::super::Pictures;
use super::card;
use crate::drawing::Painting;
use crate::drawing::guard::Panics;
use crate::logging::Log;
use crate::scenes::Scene;

/// More than a turn of three every half second reaches in ten seconds.
const CARDS: u8 = 63;
const RED: [u8; 4] = [0, 0, 255, 255];

struct NoMemory;

impl ImageOpener for NoMemory {
    fn open(&self, _: &str, _: usize) -> io::Result<Arc<dyn ImageMemory>> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// A drawing thread with nothing else to draw.
fn painting(folder: &Path) -> Painting {
    Painting {
        assets: folder.to_path_buf(),
        program: folder.to_path_buf(),
        scenes: Default::default(),
        frames: SharedFrames::new(),
        sensors: Arc::new(SensorStore::new()),
        history: Arc::new(History::new(Duration::from_secs(1))),
        locale: Locale::INVARIANT,
        rate: Default::default(),
        meters: Default::default(),
        studio: Default::default(),
        mail: crate::mailbox().0,
        log: Log::silent(),
        plugins: Arc::new(PluginImages::new(Box::new(NoMemory))),
    }
}

/// A profile that shows a red picture of its own, which nothing else asks for.
fn publish(painting: &Painting, folder: &Path, number: u8) -> std::io::Result<Guid> {
    let file = folder.join(format!("{number}.png"));
    let red = Pixels::new(4, 4, RED.repeat(16)).and_then(|pixels| pixels.to_png());
    std::fs::write(&file, red.map_err(std::io::Error::other)?)?;
    let mut item = ImageItem::default();
    item.image.file_path = Some(file.to_string_lossy().into_owned());
    (item.base.x, item.base.y) = (0, 0);
    (item.image.width, item.image.height) = (100, 100);
    let profile = Profile {
        guid: card(number),
        width: 100,
        height: 100,
        ..Profile::default()
    };
    painting.scenes.publish(Scene {
        profile,
        items: vec![DisplayItem::Image(item)].into(),
    });
    Ok(card(number))
}

fn red(frame: &Frame) -> bool {
    let middle = 50 * frame.stride() + 50 * 4;
    frame.data().get(middle..middle + 4) == Some(&RED[..])
}

/// `TouchProfileImages` of the C#: a picture that only a preview shows is not dropped
/// while its card waits for its turn.
#[test]
fn the_pictures_of_many_previews_are_not_dropped_between_two_turns() -> std::io::Result<()> {
    let folder = std::env::temp_dir().join(format!("ip-app-kept-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let painting = painting(&folder);
    let cards = (1..=CARDS).map(|number| publish(&painting, &folder, number));
    let cards = cards.collect::<std::io::Result<Vec<_>>>()?;
    painting.studio.lock().previews = cards;
    let mut renderer = Renderer::new();
    let (mut pictures, mut panics) = (Pictures::default(), Panics::default());
    let mut placeholders = 0;
    // Thirty seconds of rounds; the first turns ask for the pictures.
    for round in 0..60_u32 {
        let now = Duration::from_millis(500) * round;
        assert!(pictures.round(&painting, &mut renderer, &mut panics, now));
        let made = std::mem::take(&mut painting.studio.lock().made_previews);
        if round > u32::from(CARDS) / 3 + 1 {
            placeholders += made.values().filter(|frame| !red(frame)).count();
        } else {
            // For the loading threads.
            thread::sleep(Duration::from_millis(40));
        }
    }
    std::fs::remove_dir_all(&folder)?;
    assert_eq!(placeholders, 0, "a picture was dropped and asked for again");
    Ok(())
}
