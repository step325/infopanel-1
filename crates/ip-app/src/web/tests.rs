//! The names the server answers to, and what it asks of the drawing. The nearest tests
//! are those of `ip-web`, which have a source of their own and no settings.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use ip_model::Guid;
use ip_render::SharedFrames;
use ip_web::{PanelSource, ProfileSummary};

use super::allowed_hosts;
use super::source::{IDLE_AFTER, Source};
use crate::fps::Rate;
use crate::logging::Log;
use crate::mail::mailbox;

fn names() -> Vec<String> {
    vec!["PC".to_owned(), "pc.example.lan".to_owned()]
}

/// The one open point of `ip-web`: the page opened with the name of the computer. Only
/// where others can reach the server.
#[test]
fn the_names_of_the_computer_are_accepted_where_others_can_reach_the_server() {
    for reachable in ["192.168.1.10", "0.0.0.0", "::", "10.0.0.2"] {
        let accepted = allowed_hosts(reachable, names());
        assert_eq!(
            accepted,
            ["PC", "PC.local", "pc.example.lan"],
            "{reachable}"
        );
    }
    for local in ["127.0.0.1", "127.0.0.2", "::1", "localhost", "LocalHost"] {
        assert!(allowed_hosts(local, names()).is_empty(), "{local}");
    }
}

fn source() -> (Arc<Source>, Guid) {
    let (mail, _inbox) = mailbox();
    let rate = Rate::default();
    rate.set(30);
    let source = Arc::new(Source::new(SharedFrames::new(), rate, mail, Log::silent()));
    let guid: Guid = "11111111-1111-1111-1111-111111111111".parse().unwrap();
    let summary = ProfileSummary {
        name: "One".to_owned(),
        width: 200,
        height: 100,
    };
    source.show(vec![(guid, summary)]);
    (source, guid)
}

/// A profile asked for is wanted drawn until nobody has asked for a while.
#[test]
fn a_profile_is_watched_from_its_first_request_until_nobody_asks_any_more() {
    let (source, guid) = source();
    assert!(source.watched(Instant::now()).is_empty());
    assert!(source.frame(5).is_none(), "no such profile");
    let asked = Instant::now();
    // Nothing draws here: the request waits a while and gives up.
    assert!(source.frame(0).is_none());
    assert!(asked.elapsed() < Duration::from_secs(4));
    assert_eq!(
        source
            .watched(Instant::now())
            .into_iter()
            .collect::<Vec<_>>(),
        [guid]
    );
    assert!(source.watched(Instant::now() + IDLE_AFTER).is_empty());
}

/// Stopping the server must not wait for a picture that is not coming.
#[test]
fn a_request_that_waits_for_a_picture_gives_up_when_the_server_stops() {
    let (source, _) = source();
    let (answered, at) = channel();
    let asking = source.clone();
    thread::spawn(move || answered.send(asking.frame(0).is_none()).unwrap());
    thread::sleep(Duration::from_millis(100));
    source.stopping(true);
    assert!(at.recv_timeout(Duration::from_millis(600)).unwrap());
}

/// How many pictures the drawing is asked for in the second after `from`.
fn drawn(frames: &SharedFrames, from: Duration) -> usize {
    let step = |milli| frames.due(from + Duration::from_millis(milli)).len();
    (0..1000).map(step).sum()
}

/// A profile shown only on the web follows the frame rate of the settings while the page
/// stays open, as the windows do.
#[test]
fn the_rate_of_a_watched_profile_follows_the_settings() {
    let (mail, _inbox) = mailbox();
    let (rate, frames) = (Rate::default(), SharedFrames::new());
    rate.set(1);
    let source = Source::new(frames.clone(), rate.clone(), mail, Log::silent());
    source.set_refresh(16);
    let summary = ProfileSummary {
        name: "One".to_owned(),
        width: 200,
        height: 100,
    };
    source.show(vec![(Guid::default(), summary)]);
    let first = source.watch(0);
    assert!(drawn(&frames, Duration::from_secs(10)) <= 2);
    rate.set(60);
    drop(source.watch(0));
    drop(first);
    let fast = drawn(&frames, Duration::from_secs(20));
    assert!((50..=62).contains(&fast), "{fast}");
    source.set_refresh(1000);
    drop(source.watch(0));
    assert!(drawn(&frames, Duration::from_secs(30)) <= 2);
}
