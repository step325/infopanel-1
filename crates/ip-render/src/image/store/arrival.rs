//! What the loader has sent back, put into the cache.

use std::time::Duration;

use ip_svg::Picture;

use super::super::asset::{Asset, Prepared};
use super::super::loader::{Content, Loaded};
use super::super::vector::Vector;
use super::{Entry, ImageStore};

impl ImageStore {
    /// Takes what has been loaded since the last frame.
    pub(crate) fn receive(&mut self, now: Duration) {
        for loaded in self.loader.take() {
            self.accept(loaded, now);
        }
    }

    fn accept(&mut self, loaded: Loaded, now: Duration) {
        let Loaded {
            key,
            ticket,
            content,
        } = loaded;
        match content {
            Content::First(content) => self.first(key, ticket, content, now),
            Content::Sized(picture) => self.sized(key, ticket, picture, now),
        }
    }

    /// A drawing, or why there is none: then what is on screen stays.
    fn sized(&mut self, key: String, ticket: u64, picture: Result<Picture, String>, now: Duration) {
        // Anything else was asked of a file or of a size no longer held.
        let Some(vector) = self.vector(&key) else {
            return;
        };
        let replaced = vector.waited_bytes(ticket);
        let Some(reserved) = vector.reserved(ticket) else {
            return;
        };
        let taken = picture.and_then(|picture| {
            let more = picture.pixels.len().saturating_sub(reserved);
            let free = self.room(more, replaced, now);
            let vector: Option<&mut Vector> = self.vector(&key);
            let room = free.saturating_add(reserved);
            vector.map_or(Ok(()), |vector| vector.accept(ticket, &picture, room))
        });
        if let Err(reason) = taken {
            if let Some(vector) = self.vector(&key) {
                vector.fail(ticket, ip_svg::may_pass(&reason), now);
            }
            self.report(key, reason);
        }
    }

    /// Refuses an SVG whose file cannot be held with the others.
    fn admitted(&self, key: &str, content: Prepared) -> Result<Prepared, String> {
        match &content {
            Prepared::Svg { bytes, .. } if !self.file_fits(key, bytes.len()) => {
                Err("the SVG files held are too large".to_owned())
            }
            _ => Ok(content),
        }
    }

    fn first(
        &mut self,
        key: String,
        ticket: u64,
        content: Result<Prepared, String>,
        now: Duration,
    ) {
        let content = content.and_then(|content| self.admitted(&key, content));
        let mut asset = content.and_then(|content| Asset::decode(content, now));
        let first = self.pending.get(&key).filter(|p| p.ticket == ticket);
        let failure = if let Some(pending) = first {
            let (asked, persistent) = (pending.asked, pending.persistent);
            self.pending.remove(&key);
            // A picture cut short keeps its size, as in the C#, and draws nothing.
            let failure = match &mut asset {
                Ok(asset) => (!asset.is_whole()).then(|| "cut short".to_owned()),
                Err(reason) => Some(reason.clone()),
            };
            let mut entry = Entry::new(asset.unwrap_or(Asset::Failed), asked, now, persistent);
            entry.ended(failure.as_deref(), now);
            self.entries.insert(key.clone(), entry);
            failure
        } else {
            // Anything else was asked before the picture was dropped or invalidated.
            let entry = self.entries.get_mut(&key);
            entry.and_then(|entry| entry.replace(ticket, asset, now))
        };
        if let Some(reason) = failure {
            self.report(key, reason);
        }
    }
}
