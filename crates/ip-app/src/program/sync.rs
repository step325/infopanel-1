//! The profiles handed to the drawing thread and to the overlay windows, and what the
//! two threads of the interface and of the drawing exchange.

use std::collections::HashSet;
use std::time::Instant;

use ip_editor::{ProgramRules, visible_profiles};
use ip_model::{Guid, Profile};
use ip_ui::{AppState, Notice};

use super::{Canvas, Program, SOURCE};
use crate::startup::Mode;

/// The pictures of panels kept for when they come back on the screen.
const KEPT_PICTURES: usize = 64;
/// The title of what is said when no video can be played.
const VIDEOS: &str = "Videos are not played";

impl Program {
    /// Publishes the profiles somebody looks at, also from the web, or a panel shows,
    /// and makes the overlay windows those of the active ones (CFG-29).
    pub(super) fn sync(&mut self, state: &AppState) {
        let known: Vec<Profile> = state.known_profiles().cloned().collect();
        let ids: HashSet<Guid> = known.iter().map(|profile| profile.guid).collect();
        self.publisher.retain(&ids);
        let rules = ProgramRules::from(&state.settings);
        let shell = self.shell.as_ref();
        let front = self.front.watch(rules.enabled, Instant::now(), shell);
        let visible = visible_profiles(&known, front, rules);
        let fed = self.panels.profiles();
        self.show_on_web(&known);
        let asked = self.system.web.watched();
        let mut shown = Vec::new();
        for profile in &known {
            let guid = profile.guid;
            let open = visible.contains(&guid);
            if open {
                self.waiting.remove(&guid);
            } else if profile.active && self.waiting.insert(guid) {
                let why = "which is not in front";
                let said = format!("{:?} waits for its program, {why}", profile.name);
                self.log.info(SOURCE, &said);
            }
            let looked_at = state.wanted_canvas() == Some(guid)
                || state.wanted_previews().contains(&guid)
                || asked.contains(&guid);
            // A panel shows its profile whether or not it has a window.
            let drawn = open || fed.contains(&guid);
            if !drawn && !looked_at {
                continue;
            }
            // Only the start of a window or of a panel may move a damaged file aside.
            let mode = if drawn { Mode::Run } else { Mode::Tool };
            let session = state.sessions.get(&guid);
            let stale = self.publisher.publish(&state.store, session, profile, mode);
            self.studio.lock().stale.extend(stale);
            if open && self.publisher.scenes.get(guid).is_some() {
                shown.push(profile.clone());
            }
        }
        if let Some(windows) = &mut self.windows {
            windows.sync(&shown);
        }
    }

    /// Tells the user what was found wrong in the elements read for the windows.
    pub(super) fn warn_of_the_reads(&mut self, state: &mut AppState) {
        let found = self.publisher.take_warnings();
        found.into_iter().for_each(|warning| state.warn(warning));
    }

    /// Says what the screen needs and takes what has been drawn for it.
    pub(super) fn exchange(&mut self, state: &mut AppState) {
        let wanted = state.wanted_thumbnails().to_vec();
        let marks = self.editing.marks(state);
        let mut desk = self.studio.lock();
        desk.previews = state.wanted_previews().to_vec();
        desk.canvas = state.wanted_canvas();
        desk.edited = state.selected();
        desk.marks = marks;
        desk.thumbnails.clone_from(&wanted);
        let no_videos = desk.no_videos.take();
        state.previews.extend(desk.made_previews.drain());
        let made = std::mem::take(&mut desk.made_thumbnails);
        drop(desk);
        if let Some(why) = no_videos {
            state.notify(Notice::error(VIDEOS, why.clone()));
            state.videos_unavailable = Some(why);
        }
        if self.thumbnails.len() > KEPT_PICTURES {
            self.thumbnails.clear();
        }
        for (thumbnail, frame) in made {
            self.thumbnails.insert(thumbnail.clone(), frame.clone());
            state.thumbnails.insert(thumbnail, frame);
        }
        // What left the screen for a while comes back as it was.
        state.thumbnails.retain(|shown, _| wanted.contains(shown));
        for thumbnail in wanted {
            if let Some(frame) = self.thumbnails.get(&thumbnail) {
                let back = || frame.clone();
                state.thumbnails.entry(thumbnail).or_insert_with(back);
            }
        }
        self.canvas_round(state);
    }

    /// The canvas of the Design page reads the frame the drawing thread shares (CFG-35).
    fn canvas_round(&mut self, state: &mut AppState) {
        let wanted = state.wanted_canvas();
        if self.canvas.as_ref().map(|canvas| canvas.profile) != wanted {
            self.canvas = wanted.map(|profile| Canvas {
                profile,
                subscription: self.feed.frames.subscribe(profile, self.feed.rate.get()),
                taken: 0,
            });
        }
        let Some(canvas) = &mut self.canvas else {
            return;
        };
        let Some(found) = canvas.subscription.latest() else {
            return;
        };
        if found.number != canvas.taken || !state.canvas.contains_key(&canvas.profile) {
            state.canvas.insert(canvas.profile, (*found.frame).clone());
            canvas.taken = found.number;
        }
    }
}
