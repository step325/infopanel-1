//! The life of one cached picture.

use std::time::Duration;

use super::super::asset::Asset;
use super::super::source::is_url;
use super::super::vector::pause;

/// A picture not asked for this long is dropped, unless it is persistent.
const LIFE: Duration = Duration::from_secs(10);
/// After a failed refresh of a good picture the next is not tried before this.
const RETRY: Duration = Duration::from_secs(10);

pub(super) struct Entry {
    pub(super) asset: Asset,
    /// When the download of what is shown, or of the last attempt, was asked.
    loaded: Duration,
    pub(super) used: Duration,
    pub(super) persistent: bool,
    not_before: Duration,
    /// The ticket and time of the refresh on its way.
    refreshing: Option<(u64, Duration)>,
    /// When a failed picture is asked again, for a reason that may pass.
    again: Option<Duration>,
    /// Such failures in a row.
    passed: u8,
}

impl Entry {
    pub(super) fn new(asset: Asset, asked: Duration, now: Duration, persistent: bool) -> Self {
        Self {
            asset,
            loaded: asked,
            used: now,
            persistent,
            not_before: Duration::ZERO,
            refreshing: None,
            again: None,
            passed: 0,
        }
    }

    pub(super) fn expired(&self, now: Duration) -> bool {
        !self.persistent && now.saturating_sub(self.used) >= LIFE
    }

    /// Notes how the last load ended. A failed picture is asked again after a pause
    /// when `reason` may pass, and never when the file is refused.
    pub(super) fn ended(&mut self, reason: Option<&str>, now: Duration) {
        let failed = matches!(self.asset, Asset::Failed);
        if failed && reason.is_some_and(ip_svg::may_pass) {
            self.again = Some(now + pause(self.passed));
            self.passed = self.passed.saturating_add(1);
        } else {
            self.again = None;
            if !failed {
                self.passed = 0;
            }
        }
    }

    /// Whether the picture of `key` is to be loaded again: after a failure that may
    /// pass, or for a web address at its `interval`.
    pub(super) fn due(&self, key: &str, interval: i32, now: Duration) -> bool {
        if self.refreshing.is_some() {
            return false;
        }
        if self.again.is_some_and(|again| now >= again) {
            return true;
        }
        let Ok(seconds @ 1..) = u64::try_from(interval) else {
            return false;
        };
        let age = now.saturating_sub(self.loaded);
        now >= self.not_before && is_url(key) && age >= Duration::from_secs(seconds)
    }

    pub(super) fn refresh(&mut self, ticket: u64, persistent: bool, now: Duration) {
        self.refreshing = Some((ticket, now));
        self.persistent = persistent;
    }

    /// Takes the answer to a later load and says why it was not taken. A good picture
    /// stays when the download fails, as in the Linux port; the C# replaces it with an
    /// empty one.
    pub(super) fn replace(
        &mut self,
        ticket: u64,
        asset: Result<Asset, String>,
        now: Duration,
    ) -> Option<String> {
        let (_, asked) = self.refreshing.take_if(|(wanted, _)| *wanted == ticket)?;
        self.loaded = asked;
        let failure = self.take(asset, asked);
        self.ended(failure.as_deref(), now);
        failure
    }

    /// Puts `asset`, asked at `asked`, in the place of what is shown, if it can be.
    fn take(&mut self, asset: Result<Asset, String>, asked: Duration) -> Option<String> {
        let whole = asset.and_then(|mut asset| {
            let whole = asset.is_whole();
            whole.then_some(asset).ok_or("cut short".to_owned())
        });
        match whole {
            Ok(mut asset) => {
                if let (Asset::Svg(old), Asset::Svg(new)) = (&mut self.asset, &mut asset) {
                    new.adopt(old);
                }
                self.asset = asset;
                None
            }
            Err(reason) => {
                if !matches!(self.asset, Asset::Failed) {
                    self.not_before = asked + RETRY;
                }
                Some(reason)
            }
        }
    }
}
