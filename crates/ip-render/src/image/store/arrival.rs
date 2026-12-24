//! What the loader has sent back, put into the cache.

use std::time::Duration;

use ip_svg::Picture;

use super::super::asset::{Asset, Prepared};
use super::super::loader::{Content, Loaded};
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
            Content::Sized(size, picture) => self.sized(key, ticket, size, picture),
        }
    }

    /// A size the helper cannot draw leaves the whole picture failed: neither the next
    /// frame nor another size asks again.
    fn sized(
        &mut self,
        key: String,
        ticket: u64,
        size: (u32, u32),
        picture: Result<Picture, String>,
    ) {
        let Some(entry) = self.entries.get_mut(&key) else {
            return;
        };
        let Asset::Svg(vector) = &mut entry.asset else {
            return;
        };
        // Anything else was asked of a file or of a size no longer held.
        if !vector.expects(size, ticket) {
            return;
        }
        if let Err(reason) = picture.and_then(|picture| vector.accept(size, &picture)) {
            entry.asset = Asset::Failed;
            self.report(key, reason);
        }
    }

    fn first(
        &mut self,
        key: String,
        ticket: u64,
        content: Result<Prepared, String>,
        now: Duration,
    ) {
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
            let entry = Entry::new(asset.unwrap_or(Asset::Failed), asked, now, persistent);
            self.entries.insert(key.clone(), entry);
            failure
        } else {
            // Anything else was asked before the picture was dropped or invalidated.
            let entry = self.entries.get_mut(&key);
            entry.and_then(|entry| entry.replace(ticket, asset))
        };
        if let Some(reason) = failure {
            self.report(key, reason);
        }
    }
}
